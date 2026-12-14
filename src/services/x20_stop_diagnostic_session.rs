use crate::{KwpNrc, KwpService, KwpServiceRequest, KwpServiceResponse};

#[allow(non_camel_case_types)]
pub struct x20_StopDiagnosticSession;
impl KwpService for x20_StopDiagnosticSession {
    crate::service::service_conversions!();
    const SID: u8 = 0x20;
    type Request<'a> = x20_StopDiagnosticSessionRequest;
    type Response<'a> = x20_StopDiagnosticSessionResponse;
    fn matches_response(_request: &Self::Request<'_>, _response: &Self::Response<'_>) -> bool {
        true
    }
}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct x20_StopDiagnosticSessionRequest;

impl<'a> TryFrom<&'a [u8]> for x20_StopDiagnosticSessionRequest {
    type Error = KwpNrc;
    fn try_from(data: &'a [u8]) -> Result<Self, KwpNrc> {
        if !data.is_empty() {
            return Err(KwpNrc::INVALID_FORMAT);
        }
        Ok(Self)
    }
}
crate::service::impl_payload_conversion!(x20_StopDiagnosticSessionRequest);
impl x20_StopDiagnosticSessionRequest {
    pub const LEN: usize = 0;

    fn encode_into(&self, _buf: &mut [u8]) -> Result<usize, KwpNrc> {
        Ok(0)
    }
}
impl<'a> KwpServiceRequest<'a> for x20_StopDiagnosticSessionRequest {}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct x20_StopDiagnosticSessionResponse;

impl<'a> TryFrom<&'a [u8]> for x20_StopDiagnosticSessionResponse {
    type Error = KwpNrc;
    fn try_from(data: &'a [u8]) -> Result<Self, KwpNrc> {
        if !data.is_empty() {
            return Err(KwpNrc::INVALID_FORMAT);
        }
        Ok(Self)
    }
}
crate::service::impl_payload_conversion!(x20_StopDiagnosticSessionResponse);
impl x20_StopDiagnosticSessionResponse {
    pub const LEN: usize = 0;

    fn encode_into(&self, _buf: &mut [u8]) -> Result<usize, KwpNrc> {
        Ok(0)
    }
}
impl<'a> KwpServiceResponse<'a> for x20_StopDiagnosticSessionResponse {}
