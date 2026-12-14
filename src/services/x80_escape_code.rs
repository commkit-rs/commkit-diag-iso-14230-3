use crate::{KwpNrc, KwpService, KwpServiceRequest, KwpServiceResponse};

#[allow(non_camel_case_types)]
pub struct x80_EscapeCode;
impl KwpService for x80_EscapeCode {
    crate::service::service_conversions!();
    const SID: u8 = 0x80;
    type Request<'a> = x80_EscapeCodeRequest<'a>;
    type Response<'a> = x80_EscapeCodeResponse<'a>;
    fn matches_response(request: &Self::Request<'_>, response: &Self::Response<'_>) -> bool {
        request.manufacturer_service_id == response.manufacturer_service_id
    }
}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct x80_EscapeCodeRequest<'a> {
    pub manufacturer_service_id: u8,
    pub record_value: &'a [u8],
}

impl<'a> TryFrom<&'a [u8]> for x80_EscapeCodeRequest<'a> {
    type Error = KwpNrc;
    fn try_from(data: &'a [u8]) -> Result<Self, KwpNrc> {
        if data.is_empty() {
            return Err(KwpNrc::INVALID_FORMAT);
        }
        Ok(Self {
            manufacturer_service_id: data[0],
            record_value: &data[1..],
        })
    }
}
crate::service::impl_payload_conversion!(x80_EscapeCodeRequest<'_>);
impl<'a> x80_EscapeCodeRequest<'a> {
    fn encode_into(&self, buf: &mut [u8]) -> Result<usize, KwpNrc> {
        crate::encoding::write(buf, &[&[self.manufacturer_service_id], self.record_value])
    }
}
impl<'a> KwpServiceRequest<'a> for x80_EscapeCodeRequest<'a> {
    fn manufacturer_service_id(&self) -> Option<u8> {
        Some(self.manufacturer_service_id)
    }
}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct x80_EscapeCodeResponse<'a> {
    pub manufacturer_service_id: u8,
    pub record_value: &'a [u8],
}

impl<'a> TryFrom<&'a [u8]> for x80_EscapeCodeResponse<'a> {
    type Error = KwpNrc;
    fn try_from(data: &'a [u8]) -> Result<Self, KwpNrc> {
        if data.is_empty() {
            return Err(KwpNrc::INVALID_FORMAT);
        }
        Ok(Self {
            manufacturer_service_id: data[0],
            record_value: &data[1..],
        })
    }
}
crate::service::impl_payload_conversion!(x80_EscapeCodeResponse<'_>);
impl<'a> x80_EscapeCodeResponse<'a> {
    fn encode_into(&self, buf: &mut [u8]) -> Result<usize, KwpNrc> {
        crate::encoding::write(buf, &[&[self.manufacturer_service_id], self.record_value])
    }
}
impl<'a> KwpServiceResponse<'a> for x80_EscapeCodeResponse<'a> {}
