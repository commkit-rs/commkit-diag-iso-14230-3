use crate::KwpEncodeFn;
use crate::message::{ResponseEnvelope, classify_response};
use crate::services::{x3E_TesterPresent, x3E_TesterPresentRequest};
use crate::{KwpNrc, KwpService, KwpServiceRequest};
use commkit::{Duration, Instant};
use commkit_diag::Deadline;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KwpClientConfig {
    pub p2_client: Duration,
    pub p2_star_client: Duration,
    pub p3_client: Duration,
    /// Bounded wait for request transmission, separate from P2.
    pub tx_timeout: Duration,
}
impl Default for KwpClientConfig {
    fn default() -> Self {
        Self {
            p2_client: Duration::from_ticks(150_000),
            p2_star_client: Duration::from_ticks(5_500_000),
            p3_client: Duration::from_ticks(2_000_000),
            tx_timeout: Duration::from_ticks(30_000_000),
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KwpClientError {
    Busy,
    Send(KwpNrc),
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KwpClientEvent<'a> {
    Ignored,
    ResponsePending { request_sid: u8 },
    Positive { request_sid: u8, payload: &'a [u8] },
    Negative { request_sid: u8, nrc: KwpNrc },
    NoResponseExpected { request_sid: u8 },
    InvalidResponse { request_sid: u8 },
    Timeout { request_sid: u8 },
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct OutstandingRequest {
    request_sid: u8,
    deadline: Deadline<Instant>,
    awaiting_tx: bool,
    suppressed: bool,
    manufacturer: Option<u8>,
    response_pending: bool,
}
pub struct KwpClient {
    pub config: KwpClientConfig,
    outstanding: Option<OutstandingRequest>,
    keep_alive: bool,
    p3_deadline: Option<Deadline<Instant>>,
}
impl KwpClient {
    pub const fn new(config: KwpClientConfig) -> Self {
        Self {
            config,
            outstanding: None,
            keep_alive: false,
            p3_deadline: None,
        }
    }
    pub const fn outstanding_request_sid(&self) -> Option<u8> {
        match self.outstanding {
            Some(request) => Some(request.request_sid),
            None => None,
        }
    }
    pub const fn is_busy(&self) -> bool {
        self.outstanding.is_some()
    }
    pub fn cancel(&mut self, now: Instant) {
        self.conclude(now);
    }
    pub const fn keep_alive(&self) -> bool {
        self.keep_alive
    }
    pub(crate) fn keep_alive_due(&self, now: Instant) -> bool {
        !self.is_busy() && self.keep_alive && self.p3_deadline.is_some_and(|d| d.elapsed(now))
    }
    pub fn set_keep_alive(&mut self, now: Instant, enable: bool) {
        self.keep_alive = enable;
        self.restart_p3(now);
    }

    /// Callback accepts/enqueues the request. Call request_tx_done on physical
    /// completion (also required for suppressed requests and automatic TesterPresent).
    /// This raw API classifies envelopes; use start for typed request-echo validation.
    pub fn send_request<'r, S: KwpService, F>(
        &mut self,
        now: Instant,
        request: &S::Request<'r>,
        send: &mut F,
    ) -> Result<(), KwpClientError>
    where
        F: FnMut(&KwpEncodeFn<'_>) -> Result<(), KwpNrc>,
    {
        if self.is_busy() {
            return Err(KwpClientError::Busy);
        }
        send(&|out| S::request_to(request, out)).map_err(KwpClientError::Send)?;
        let suppressed = request.suppresses_response();
        self.begin(now, S::SID, suppressed, request.manufacturer_service_id());
        Ok(())
    }
    pub(crate) fn begin(
        &mut self,
        now: Instant,
        sid: u8,
        suppressed: bool,
        manufacturer: Option<u8>,
    ) {
        self.p3_deadline = None;
        self.outstanding = Some(OutstandingRequest {
            request_sid: sid,
            deadline: Deadline::after(now, self.config.tx_timeout),
            awaiting_tx: true,
            suppressed,
            manufacturer,
            response_pending: false,
        });
    }
    pub(crate) fn awaiting_tx(&self) -> bool {
        self.outstanding.is_some_and(|r| r.awaiting_tx)
    }
    /// Returns a terminal timeout if the completion arrived after the TX deadline.
    pub fn request_tx_done(&mut self, at: Instant) -> Option<KwpClientEvent<'static>> {
        if !self.awaiting_tx() {
            return None;
        }
        if let Some(event) = self.timeout_event(at) {
            return Some(event);
        }
        if let Some(request) = self.outstanding.as_mut() {
            request.awaiting_tx = false;
            request.deadline = Deadline::after(at, self.config.p2_client);
        }
        None
    }
    pub(crate) fn timeout_event(&mut self, now: Instant) -> Option<KwpClientEvent<'static>> {
        let request = self.outstanding?;
        if !request.deadline.elapsed(now) {
            return None;
        }
        self.conclude(now);
        Some(
            if !request.awaiting_tx && request.suppressed && !request.response_pending {
                KwpClientEvent::NoResponseExpected {
                    request_sid: request.request_sid,
                }
            } else {
                KwpClientEvent::Timeout {
                    request_sid: request.request_sid,
                }
            },
        )
    }
    pub fn handle_response<'a>(&mut self, now: Instant, response: &'a [u8]) -> KwpClientEvent<'a> {
        if let Some(event) = self.timeout_event(now) {
            return event;
        }
        let Some(request) = self.outstanding else {
            return KwpClientEvent::Ignored;
        };
        if request.awaiting_tx {
            return KwpClientEvent::Ignored;
        }
        self.handle_envelope(
            now,
            request.request_sid,
            classify_response(request.request_sid, request.manufacturer, response),
        )
    }
    pub(crate) fn handle_envelope<'a>(
        &mut self,
        now: Instant,
        sid: u8,
        envelope: ResponseEnvelope<'a>,
    ) -> KwpClientEvent<'a> {
        match envelope {
            ResponseEnvelope::Negative(nrc) if nrc.is_response_pending() => {
                if let Some(request) = self.outstanding.as_mut() {
                    request.response_pending = true;
                    request.deadline = Deadline::after(now, self.config.p2_star_client);
                }
                KwpClientEvent::ResponsePending { request_sid: sid }
            }
            ResponseEnvelope::Negative(nrc) => {
                self.conclude(now);
                KwpClientEvent::Negative {
                    request_sid: sid,
                    nrc,
                }
            }
            ResponseEnvelope::Positive(payload) => {
                self.conclude(now);
                KwpClientEvent::Positive {
                    request_sid: sid,
                    payload,
                }
            }
            ResponseEnvelope::Malformed => {
                self.conclude(now);
                KwpClientEvent::InvalidResponse { request_sid: sid }
            }
            ResponseEnvelope::Unmatched => KwpClientEvent::Ignored,
        }
    }
    /// Advances raw exchanges and optionally enqueues TesterPresent. Report its TX
    /// completion and incoming replies using the same methods as any other request.
    pub fn poll<F>(
        &mut self,
        now: Instant,
        send: &mut F,
    ) -> Result<Option<KwpClientEvent<'static>>, KwpClientError>
    where
        F: FnMut(&KwpEncodeFn<'_>) -> Result<(), KwpNrc>,
    {
        if let Some(event) = self.timeout_event(now) {
            return Ok(Some(event));
        }
        if !self.is_busy() && self.keep_alive && self.p3_deadline.is_some_and(|d| d.elapsed(now)) {
            self.send_request::<x3E_TesterPresent, _>(
                now,
                &x3E_TesterPresentRequest::new(true),
                send,
            )?;
        }
        Ok(None)
    }
    pub(crate) fn conclude(&mut self, now: Instant) {
        self.outstanding = None;
        self.restart_p3(now);
    }
    fn restart_p3(&mut self, now: Instant) {
        self.p3_deadline = self
            .keep_alive
            .then(|| Deadline::after(now, self.config.p3_client));
    }
}
