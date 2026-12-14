use commkit::Instant;
use commkit_diag::{DiagnosticChannel, ExchangeError, ExchangeOutcome};

use crate::message::{ResponseEnvelope, classify_response};
use crate::{KwpClient, KwpClientEvent, KwpNrc, KwpService, KwpServiceRequest};

pub type KwpOutcome<T, E> = ExchangeOutcome<KwpResponse<T>, E>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KwpResponse<T> {
    Positive(T),
    Negative(KwpNrc),
    /// The request suppressed positive replies and no negative reply arrived.
    NoResponseExpected,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KwpStartError<E> {
    Busy,
    Encode(KwpNrc),
    Transport(E),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KwpExchangeEvent<'a, T, M, E> {
    Waiting,
    ResponsePending,
    Unmatched { metadata: M, payload: &'a [u8] },
    Complete(KwpOutcome<T, E>),
}

/// An in-flight typed exchange. The request remains available to validate response echoes.
pub struct KwpExchange<'c, 'r, S: KwpService, M> {
    client: &'c mut KwpClient,
    request: S::Request<'r>,
    expected: M,
    last_poll: Instant,
}

pub type KwpKeepAlive<'c, M> = KwpExchange<'c, 'static, crate::services::x3E_TesterPresent, M>;

impl KwpClient {
    /// Start a typed TesterPresent exchange when keep-alive is enabled and due.
    /// Poll the returned exchange normally, including TX completion and negative replies.
    pub fn poll_keep_alive<'c, C: DiagnosticChannel>(
        &'c mut self,
        now: Instant,
        channel: &mut C,
        destination: &C::TxMetadata,
        expected: C::RxMetadata,
        tx: &mut [u8],
    ) -> Result<Option<KwpKeepAlive<'c, C::RxMetadata>>, KwpStartError<C::Error>> {
        if self.is_busy() {
            return Err(KwpStartError::Busy);
        }
        if !self.keep_alive_due(now) {
            return Ok(None);
        }
        self.start::<crate::services::x3E_TesterPresent, C>(
            now,
            crate::services::x3E_TesterPresentRequest::new(true),
            channel,
            destination,
            expected,
            tx,
        )
        .map(Some)
    }

    /// Starts an exchange on a message channel. Use the response route provided by the
    /// transport adapter as `expected` to avoid consuming frames from other peers.
    pub fn start<'c, 'r, S: KwpService, C: DiagnosticChannel>(
        &'c mut self,
        now: Instant,
        request: S::Request<'r>,
        channel: &mut C,
        destination: &C::TxMetadata,
        expected: C::RxMetadata,
        tx: &mut [u8],
    ) -> Result<KwpExchange<'c, 'r, S, C::RxMetadata>, KwpStartError<C::Error>> {
        if self.is_busy() {
            return Err(KwpStartError::Busy);
        }
        let len = S::request_to(&request, tx).map_err(KwpStartError::Encode)?;
        let pdu = tx
            .get(..len)
            .ok_or(KwpStartError::Encode(KwpNrc::RESPONSE_TOO_LONG))?;
        channel
            .send(destination, pdu)
            .map_err(KwpStartError::Transport)?;
        let suppressed = request.suppresses_response();
        self.begin(now, S::SID, suppressed, request.manufacturer_service_id());
        Ok(KwpExchange {
            client: self,
            request,
            expected,
            last_poll: now,
        })
    }
}

impl<S: KwpService, M: PartialEq> KwpExchange<'_, '_, S, M> {
    /// Returns one terminal event, then `None` on subsequent polls. The response
    /// borrows the caller's receive buffer.
    pub fn poll<'a, C: DiagnosticChannel<RxMetadata = M>>(
        &mut self,
        now: Instant,
        channel: &mut C,
        rx: &'a mut [u8],
    ) -> Option<KwpExchangeEvent<'a, S::Response<'a>, M, C::Error>> {
        self.poll_with_matcher(now, channel, rx, |_, _| true)
    }

    /// Adds application/schema-dependent checks after the service's standard
    /// echo checks (for example a manufacturer-defined record).
    pub fn poll_with_matcher<'a, C: DiagnosticChannel<RxMetadata = M>>(
        &mut self,
        now: Instant,
        channel: &mut C,
        rx: &'a mut [u8],
        matches: impl FnOnce(&S::Request<'_>, &S::Response<'a>) -> bool,
    ) -> Option<KwpExchangeEvent<'a, S::Response<'a>, M, C::Error>> {
        use KwpExchangeEvent as Event;
        if !self.client.is_busy() {
            return None;
        }
        self.last_poll = now;
        if self.client.awaiting_tx() {
            match channel.poll_transmit(now) {
                Ok(Some(at)) => {
                    if self.client.request_tx_done(at).is_some() {
                        return Some(Event::Complete(Err(ExchangeError::TimedOut)));
                    }
                }
                Ok(None) => {}
                Err(error) => {
                    self.client.conclude(now);
                    return Some(Event::Complete(Err(ExchangeError::Transport(error))));
                }
            }
        }
        if let Some(event) = self.client.timeout_event(now) {
            return Some(Event::Complete(match event {
                KwpClientEvent::NoResponseExpected { .. } => Ok(KwpResponse::NoResponseExpected),
                _ => Err(ExchangeError::TimedOut),
            }));
        }
        if self.client.awaiting_tx() {
            return Some(Event::Waiting);
        }
        let message = match channel.poll_receive(rx) {
            Ok(Some(message)) => message,
            Ok(None) => return Some(Event::Waiting),
            Err(error) => {
                self.client.conclude(now);
                return Some(Event::Complete(Err(ExchangeError::Transport(error))));
            }
        };
        let Some(pdu) = rx.get(..message.len) else {
            self.client.conclude(now);
            return Some(Event::Complete(Err(ExchangeError::InvalidResponse)));
        };
        let envelope = classify_response(S::SID, self.request.manufacturer_service_id(), pdu);
        if message.metadata != self.expected || matches!(envelope, ResponseEnvelope::Unmatched) {
            return Some(Event::Unmatched {
                metadata: message.metadata,
                payload: pdu,
            });
        }
        if matches!(envelope, ResponseEnvelope::Positive(_)) {
            let Ok(decoded) = S::response_from(pdu) else {
                self.client.conclude(now);
                return Some(Event::Complete(Err(ExchangeError::InvalidResponse)));
            };
            if !S::matches_response(&self.request, &decoded) || !matches(&self.request, &decoded) {
                self.client.conclude(now);
                return Some(Event::Complete(Err(ExchangeError::InvalidResponse)));
            }
            self.client.conclude(now);
            return Some(Event::Complete(Ok(KwpResponse::Positive(decoded))));
        }
        match self.client.handle_envelope(now, S::SID, envelope) {
            KwpClientEvent::ResponsePending { .. } => Some(Event::ResponsePending),
            KwpClientEvent::Negative { nrc, .. } => {
                Some(Event::Complete(Ok(KwpResponse::Negative(nrc))))
            }
            _ => {
                self.client.conclude(now);
                Some(Event::Complete(Err(ExchangeError::InvalidResponse)))
            }
        }
    }
}

impl<S: KwpService, M> Drop for KwpExchange<'_, '_, S, M> {
    fn drop(&mut self) {
        if self.client.is_busy() {
            self.client.conclude(self.last_poll);
        }
    }
}
