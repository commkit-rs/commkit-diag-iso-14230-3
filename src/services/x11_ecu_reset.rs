use crate::{KwpNrc, KwpService, KwpServiceRequest, KwpServiceResponse};

#[allow(non_camel_case_types)]
pub struct x11_EcuReset;
impl KwpService for x11_EcuReset {
    crate::service::service_conversions!();
    const SID: u8 = 0x11;
    type Request<'a> = x11_EcuResetRequest;
    type Response<'a> = x11_EcuResetResponse<'a>;
    fn matches_response(_request: &Self::Request<'_>, _response: &Self::Response<'_>) -> bool {
        true
    }
}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct x11_EcuResetRequest {
    pub reset_mode: Option<u8>,
}

impl<'a> TryFrom<&'a [u8]> for x11_EcuResetRequest {
    type Error = KwpNrc;
    fn try_from(data: &'a [u8]) -> Result<Self, KwpNrc> {
        if data.len() > 1 {
            return Err(KwpNrc::INVALID_FORMAT);
        }
        Ok(Self {
            reset_mode: data.first().copied(),
        })
    }
}
crate::service::impl_payload_conversion!(x11_EcuResetRequest);
impl x11_EcuResetRequest {
    fn encode_into(&self, buf: &mut [u8]) -> Result<usize, KwpNrc> {
        crate::encoding::write(buf, &[self.reset_mode.as_slice()])
    }
}
impl<'a> KwpServiceRequest<'a> for x11_EcuResetRequest {}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct x11_EcuResetResponse<'a> {
    pub reset_status: &'a [u8],
}

impl<'a> TryFrom<&'a [u8]> for x11_EcuResetResponse<'a> {
    type Error = KwpNrc;
    fn try_from(data: &'a [u8]) -> Result<Self, KwpNrc> {
        Ok(Self { reset_status: data })
    }
}
crate::service::impl_payload_conversion!(x11_EcuResetResponse<'_>);
impl<'a> x11_EcuResetResponse<'a> {
    fn encode_into(&self, buf: &mut [u8]) -> Result<usize, KwpNrc> {
        crate::encoding::write(buf, &[self.reset_status])
    }
}
impl<'a> KwpServiceResponse<'a> for x11_EcuResetResponse<'a> {}
