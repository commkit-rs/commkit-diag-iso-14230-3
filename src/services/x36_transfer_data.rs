use crate::{KwpNrc, KwpService, KwpServiceRequest, KwpServiceResponse};

#[allow(non_camel_case_types)]
pub struct x36_TransferData;
impl KwpService for x36_TransferData {
    crate::service::service_conversions!();
    const SID: u8 = 0x36;
    type Request<'a> = x36_TransferDataRequest<'a>;
    type Response<'a> = x36_TransferDataResponse<'a>;
    fn matches_response(_request: &Self::Request<'_>, _response: &Self::Response<'_>) -> bool {
        true
    }
}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct x36_TransferDataRequest<'a> {
    pub transfer_request_parameter: &'a [u8],
}

impl<'a> TryFrom<&'a [u8]> for x36_TransferDataRequest<'a> {
    type Error = KwpNrc;
    fn try_from(data: &'a [u8]) -> Result<Self, KwpNrc> {
        Ok(Self {
            transfer_request_parameter: data,
        })
    }
}
crate::service::impl_payload_conversion!(x36_TransferDataRequest<'_>);
impl<'a> x36_TransferDataRequest<'a> {
    fn encode_into(&self, buf: &mut [u8]) -> Result<usize, KwpNrc> {
        crate::encoding::write(buf, &[self.transfer_request_parameter])
    }
}
impl<'a> KwpServiceRequest<'a> for x36_TransferDataRequest<'a> {}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct x36_TransferDataResponse<'a> {
    pub transfer_response_parameter: &'a [u8],
}

impl<'a> TryFrom<&'a [u8]> for x36_TransferDataResponse<'a> {
    type Error = KwpNrc;
    fn try_from(data: &'a [u8]) -> Result<Self, KwpNrc> {
        Ok(Self {
            transfer_response_parameter: data,
        })
    }
}
crate::service::impl_payload_conversion!(x36_TransferDataResponse<'_>);
impl<'a> x36_TransferDataResponse<'a> {
    fn encode_into(&self, buf: &mut [u8]) -> Result<usize, KwpNrc> {
        crate::encoding::write(buf, &[self.transfer_response_parameter])
    }
}
impl<'a> KwpServiceResponse<'a> for x36_TransferDataResponse<'a> {}
