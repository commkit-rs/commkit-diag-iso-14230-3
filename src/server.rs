use crate::KwpEncodeFn;
use crate::services::x7F_NegativeResponse;
use crate::{KWP_PROTOCOL_POSITIVE_RESPONSE_SID_OFFSET, KwpNrc, KwpService, KwpServiceRequest};

/// Called synchronously with a writer for a complete PDU (including the SID).
/// Invoke that writer on your TX buffer, then enqueue the initialized prefix.
pub type KwpSendFn<'s> = dyn FnMut(&KwpEncodeFn<'_>) -> Result<(), KwpNrc> + 's;
pub type KwpServerTable<'t, C, Caller> = [&'t (dyn KwpServerEntry<C, Caller> + Sync)];

pub struct KwpRequestContext<'a, Caller> {
    pub caller: &'a Caller,
    pub functional: bool,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HandlerResult<R> {
    Positive(R),
    Negative(KwpNrc),
    /// Application owns any later response, timing, and operation state.
    NoResponse,
}
pub trait KwpRequestHandler<C, Caller> {
    type Service: KwpService;
    fn request_precheck(
        &self,
        _ctx: &C,
        _request: &KwpRequestContext<'_, Caller>,
    ) -> Result<(), KwpNrc> {
        Ok(())
    }
    fn request_handle<'c>(
        &self,
        ctx: &'c mut C,
        source: &KwpRequestContext<'_, Caller>,
        request: <Self::Service as KwpService>::Request<'_>,
    ) -> HandlerResult<<Self::Service as KwpService>::Response<'c>>;
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DispatchResult {
    PositiveSent,
    PositiveSuppressed,
    Negative(KwpNrc),
    NoResponse,
}
pub trait KwpServerEntry<C, Caller> {
    fn sid(&self) -> u8;
    fn precheck(&self, ctx: &C, source: &KwpRequestContext<'_, Caller>) -> Result<(), KwpNrc>;
    fn dispatch(
        &self,
        ctx: &mut C,
        source: &KwpRequestContext<'_, Caller>,
        payload: &[u8],
        send: &mut KwpSendFn<'_>,
    ) -> Result<DispatchResult, KwpNrc>;
}
impl<C, Caller, H: KwpRequestHandler<C, Caller>> KwpServerEntry<C, Caller> for H {
    fn sid(&self) -> u8 {
        H::Service::SID
    }
    fn precheck(&self, ctx: &C, source: &KwpRequestContext<'_, Caller>) -> Result<(), KwpNrc> {
        self.request_precheck(ctx, source)
    }
    fn dispatch(
        &self,
        ctx: &mut C,
        source: &KwpRequestContext<'_, Caller>,
        payload: &[u8],
        send: &mut KwpSendFn<'_>,
    ) -> Result<DispatchResult, KwpNrc> {
        let request = match <H::Service as KwpService>::Request::try_from(payload) {
            Ok(request) => request,
            Err(nrc) => return Ok(DispatchResult::Negative(nrc)),
        };
        let suppress = request.suppresses_response();
        match self.request_handle(ctx, source, request) {
            HandlerResult::Positive(response) if !suppress => {
                send(&|out| H::Service::response_to(&response, out))?;
                Ok(DispatchResult::PositiveSent)
            }
            HandlerResult::Positive(_) => Ok(DispatchResult::PositiveSuppressed),
            HandlerResult::Negative(nrc) => Ok(DispatchResult::Negative(nrc)),
            HandlerResult::NoResponse => Ok(DispatchResult::NoResponse),
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KwpServerOutcome {
    Ignored,
    PositiveSent,
    PositiveSuppressed,
    NegativeSent(KwpNrc),
    NegativeSuppressed(KwpNrc),
    NoResponse,
}

/// Stateless service dispatch. No session timers, TesterPresent policy, NRC 0x78
/// scheduling, busy gating, retained operations, or retained reply routes.
pub struct KwpServer<'t, C, Caller> {
    table: &'t KwpServerTable<'t, C, Caller>,
}
impl<'t, C, Caller> KwpServer<'t, C, Caller> {
    pub const fn new(table: &'t KwpServerTable<'t, C, Caller>) -> Self {
        Self { table }
    }
    pub fn handle_request<F>(
        &self,
        ctx: &mut C,
        request: &[u8],
        caller: &Caller,
        functional: bool,
        send: &mut F,
    ) -> Result<KwpServerOutcome, KwpNrc>
    where
        F: FnMut(&KwpEncodeFn<'_>) -> Result<(), KwpNrc>,
    {
        let Some((&sid, payload)) = request.split_first() else {
            return Ok(KwpServerOutcome::Ignored);
        };
        let Some(entry) = self.table.iter().find(|entry| entry.sid() == sid) else {
            return finish_negative(request, KwpNrc::SERVICE_NOT_SUPPORTED, functional, send);
        };
        let source = KwpRequestContext { caller, functional };
        if let Err(nrc) = entry.precheck(ctx, &source) {
            return finish_negative(request, nrc, functional, send);
        }
        match entry.dispatch(ctx, &source, payload, send)? {
            DispatchResult::PositiveSent => Ok(KwpServerOutcome::PositiveSent),
            DispatchResult::PositiveSuppressed => Ok(KwpServerOutcome::PositiveSuppressed),
            DispatchResult::NoResponse => Ok(KwpServerOutcome::NoResponse),
            DispatchResult::Negative(nrc) => finish_negative(request, nrc, functional, send),
        }
    }
}
fn finish_negative<F>(
    request: &[u8],
    nrc: KwpNrc,
    functional: bool,
    send: &mut F,
) -> Result<KwpServerOutcome, KwpNrc>
where
    F: FnMut(&KwpEncodeFn<'_>) -> Result<(), KwpNrc>,
{
    let sid = request[0];
    if sid == crate::KwpSid::ESCAPE_CODE.raw() && request.len() < 2 {
        return Ok(KwpServerOutcome::Ignored);
    }
    if request == [crate::KwpSid::TESTER_PRESENT.raw(), 0x02]
        || (functional && nrc.suppress_for_functional())
    {
        return Ok(KwpServerOutcome::NegativeSuppressed(nrc));
    }
    send(&|out| {
        crate::service::encode(
            x7F_NegativeResponse::SID,
            &|body| {
                let payload = if sid == crate::KwpSid::ESCAPE_CODE.raw() {
                    x7F_NegativeResponse::escape(request[1], nrc)
                } else {
                    x7F_NegativeResponse::new(sid, nrc)
                };
                let encoded: crate::Encoded<'_> = (&payload, body).try_into()?;
                Ok(encoded.len())
            },
            out,
        )
    })?;
    Ok(KwpServerOutcome::NegativeSent(nrc))
}
pub const fn positive_response_sid(request_sid: u8) -> u8 {
    request_sid.wrapping_add(KWP_PROTOCOL_POSITIVE_RESPONSE_SID_OFFSET)
}
