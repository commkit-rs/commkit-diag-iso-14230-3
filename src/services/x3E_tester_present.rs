use crate::{KwpNrc, KwpService, KwpServiceRequest, KwpServiceResponse};

#[allow(non_camel_case_types)]
pub struct x3E_TesterPresent;
impl KwpService for x3E_TesterPresent {
    crate::service::service_conversions!();
    const SID: u8 = 0x3E;
    type Request<'a> = x3E_TesterPresentRequest;
    type Response<'a> = x3E_TesterPresentResponse;
    fn matches_response(_request: &Self::Request<'_>, _response: &Self::Response<'_>) -> bool {
        true
    }
}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct x3E_TesterPresentRequest {
    pub response_required: Option<u8>,
}

impl<'a> TryFrom<&'a [u8]> for x3E_TesterPresentRequest {
    type Error = KwpNrc;
    fn try_from(data: &'a [u8]) -> Result<Self, KwpNrc> {
        if data.len() > 1 {
            return Err(KwpNrc::INVALID_FORMAT);
        }
        let value = Self {
            response_required: data.first().copied(),
        };
        value.validate()?;
        Ok(value)
    }
}
crate::service::impl_payload_conversion!(x3E_TesterPresentRequest);
impl x3E_TesterPresentRequest {
    /// The omitted parameter requests a reply. Explicit 01 requests one and 02 suppresses it.
    pub const fn new(suppress_response: bool) -> Self {
        Self {
            response_required: Some(if suppress_response { 2 } else { 1 }),
        }
    }
    fn validate(&self) -> Result<(), KwpNrc> {
        if matches!(self.response_required, Some(0 | 3..=0x7f)) {
            return Err(KwpNrc::INVALID_FORMAT);
        }
        Ok(())
    }
    fn encode_into(&self, buf: &mut [u8]) -> Result<usize, KwpNrc> {
        self.validate()?;
        crate::encoding::write(buf, &[self.response_required.as_slice()])
    }
}
impl<'a> KwpServiceRequest<'a> for x3E_TesterPresentRequest {
    fn suppresses_response(&self) -> bool {
        self.response_required == Some(2)
    }
}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct x3E_TesterPresentResponse;

impl<'a> TryFrom<&'a [u8]> for x3E_TesterPresentResponse {
    type Error = KwpNrc;
    fn try_from(data: &'a [u8]) -> Result<Self, KwpNrc> {
        if !data.is_empty() {
            return Err(KwpNrc::INVALID_FORMAT);
        }
        Ok(Self)
    }
}
crate::service::impl_payload_conversion!(x3E_TesterPresentResponse);
impl x3E_TesterPresentResponse {
    pub const LEN: usize = 0;

    fn encode_into(&self, _buf: &mut [u8]) -> Result<usize, KwpNrc> {
        Ok(0)
    }
}
impl<'a> KwpServiceResponse<'a> for x3E_TesterPresentResponse {}
