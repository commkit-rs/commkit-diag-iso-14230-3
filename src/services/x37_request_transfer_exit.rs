use crate::{KwpNrc, KwpService, KwpServiceRequest, KwpServiceResponse};

#[allow(non_camel_case_types)]
pub struct x37_RequestTransferExit;
impl KwpService for x37_RequestTransferExit {
    crate::service::service_conversions!();
    const SID: u8 = 0x37;
    type Request<'a> = x37_RequestTransferExitRequest<'a>;
    type Response<'a> = x37_RequestTransferExitResponse<'a>;
    fn matches_response(_request: &Self::Request<'_>, _response: &Self::Response<'_>) -> bool {
        true
    }
}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct x37_RequestTransferExitRequest<'a> {
    pub transfer_request_parameter: &'a [u8],
}

impl<'a> TryFrom<&'a [u8]> for x37_RequestTransferExitRequest<'a> {
    type Error = KwpNrc;
    fn try_from(data: &'a [u8]) -> Result<Self, KwpNrc> {
        Ok(Self {
            transfer_request_parameter: data,
        })
    }
}
crate::service::impl_payload_conversion!(x37_RequestTransferExitRequest<'_>);
impl<'a> x37_RequestTransferExitRequest<'a> {
    fn encode_into(&self, buf: &mut [u8]) -> Result<usize, KwpNrc> {
        crate::encoding::write(buf, &[self.transfer_request_parameter])
    }
}
impl<'a> KwpServiceRequest<'a> for x37_RequestTransferExitRequest<'a> {}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct x37_RequestTransferExitResponse<'a> {
    pub transfer_response_parameter: &'a [u8],
}

impl<'a> TryFrom<&'a [u8]> for x37_RequestTransferExitResponse<'a> {
    type Error = KwpNrc;
    fn try_from(data: &'a [u8]) -> Result<Self, KwpNrc> {
        Ok(Self {
            transfer_response_parameter: data,
        })
    }
}
crate::service::impl_payload_conversion!(x37_RequestTransferExitResponse<'_>);
impl<'a> x37_RequestTransferExitResponse<'a> {
    fn encode_into(&self, buf: &mut [u8]) -> Result<usize, KwpNrc> {
        crate::encoding::write(buf, &[self.transfer_response_parameter])
    }
}
impl<'a> KwpServiceResponse<'a> for x37_RequestTransferExitResponse<'a> {}
