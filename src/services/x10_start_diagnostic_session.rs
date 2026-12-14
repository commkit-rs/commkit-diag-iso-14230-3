use crate::{KwpNrc, KwpService, KwpServiceRequest, KwpServiceResponse};

#[allow(non_camel_case_types)]
pub struct x10_StartDiagnosticSession;
impl KwpService for x10_StartDiagnosticSession {
    crate::service::service_conversions!();
    const SID: u8 = 0x10;
    type Request<'a> = x10_StartDiagnosticSessionRequest;
    type Response<'a> = x10_StartDiagnosticSessionResponse;
    fn matches_response(request: &Self::Request<'_>, response: &Self::Response<'_>) -> bool {
        response
            .diagnostic_mode
            .is_none_or(|mode| mode == request.diagnostic_mode)
    }
}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct x10_StartDiagnosticSessionRequest {
    pub diagnostic_mode: u8,
}

impl<'a> TryFrom<&'a [u8]> for x10_StartDiagnosticSessionRequest {
    type Error = KwpNrc;
    fn try_from(data: &'a [u8]) -> Result<Self, KwpNrc> {
        if data.len() != 1 {
            return Err(KwpNrc::INVALID_FORMAT);
        }
        Ok(Self {
            diagnostic_mode: data[0],
        })
    }
}
crate::service::impl_payload_conversion!(x10_StartDiagnosticSessionRequest);
impl x10_StartDiagnosticSessionRequest {
    pub const LEN: usize = 1;

    fn encode_into(&self, buf: &mut [u8]) -> Result<usize, KwpNrc> {
        crate::encoding::write(buf, &[&[self.diagnostic_mode]])
    }
}
impl<'a> KwpServiceRequest<'a> for x10_StartDiagnosticSessionRequest {}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct x10_StartDiagnosticSessionResponse {
    pub diagnostic_mode: Option<u8>,
}

impl<'a> TryFrom<&'a [u8]> for x10_StartDiagnosticSessionResponse {
    type Error = KwpNrc;
    fn try_from(data: &'a [u8]) -> Result<Self, KwpNrc> {
        if data.len() > 1 {
            return Err(KwpNrc::INVALID_FORMAT);
        }
        Ok(Self {
            diagnostic_mode: data.first().copied(),
        })
    }
}
crate::service::impl_payload_conversion!(x10_StartDiagnosticSessionResponse);
impl x10_StartDiagnosticSessionResponse {
    fn encode_into(&self, buf: &mut [u8]) -> Result<usize, KwpNrc> {
        crate::encoding::write(buf, &[self.diagnostic_mode.as_slice()])
    }
}
impl<'a> KwpServiceResponse<'a> for x10_StartDiagnosticSessionResponse {}
