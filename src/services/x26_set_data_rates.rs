use crate::{KwpNrc, KwpService, KwpServiceRequest, KwpServiceResponse};

#[allow(non_camel_case_types)]
pub struct x26_SetDataRates;
impl KwpService for x26_SetDataRates {
    crate::service::service_conversions!();
    const SID: u8 = 0x26;
    type Request<'a> = x26_SetDataRatesRequest;
    type Response<'a> = x26_SetDataRatesResponse;
    fn matches_response(_request: &Self::Request<'_>, _response: &Self::Response<'_>) -> bool {
        true
    }
}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct x26_SetDataRatesRequest {
    pub slow_rate: u8,
    pub medium_rate: u8,
    pub fast_rate: u8,
}

impl<'a> TryFrom<&'a [u8]> for x26_SetDataRatesRequest {
    type Error = KwpNrc;
    fn try_from(data: &'a [u8]) -> Result<Self, KwpNrc> {
        if data.len() != 3 {
            return Err(KwpNrc::INVALID_FORMAT);
        }
        Ok(Self {
            slow_rate: data[0],
            medium_rate: data[1],
            fast_rate: data[2],
        })
    }
}
crate::service::impl_payload_conversion!(x26_SetDataRatesRequest);
impl x26_SetDataRatesRequest {
    pub const LEN: usize = 3;

    fn encode_into(&self, buf: &mut [u8]) -> Result<usize, KwpNrc> {
        crate::encoding::write(
            buf,
            &[&[self.slow_rate], &[self.medium_rate], &[self.fast_rate]],
        )
    }
}
impl<'a> KwpServiceRequest<'a> for x26_SetDataRatesRequest {}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct x26_SetDataRatesResponse;

impl<'a> TryFrom<&'a [u8]> for x26_SetDataRatesResponse {
    type Error = KwpNrc;
    fn try_from(data: &'a [u8]) -> Result<Self, KwpNrc> {
        if !data.is_empty() {
            return Err(KwpNrc::INVALID_FORMAT);
        }
        Ok(Self)
    }
}
crate::service::impl_payload_conversion!(x26_SetDataRatesResponse);
impl x26_SetDataRatesResponse {
    pub const LEN: usize = 0;

    fn encode_into(&self, _buf: &mut [u8]) -> Result<usize, KwpNrc> {
        Ok(0)
    }
}
impl<'a> KwpServiceResponse<'a> for x26_SetDataRatesResponse {}
