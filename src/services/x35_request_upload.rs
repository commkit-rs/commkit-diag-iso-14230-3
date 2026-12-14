use crate::{KwpNrc, KwpService, KwpServiceRequest, KwpServiceResponse};

#[allow(non_camel_case_types)]
pub struct x35_RequestUpload;
impl KwpService for x35_RequestUpload {
    crate::service::service_conversions!();
    const SID: u8 = 0x35;
    type Request<'a> = x35_RequestUploadRequest<'a>;
    type Response<'a> = x35_RequestUploadResponse<'a>;
    fn matches_response(_request: &Self::Request<'_>, _response: &Self::Response<'_>) -> bool {
        true
    }
}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct x35_RequestUploadRequest<'a> {
    pub transfer_request_parameter: &'a [u8],
}

impl<'a> TryFrom<&'a [u8]> for x35_RequestUploadRequest<'a> {
    type Error = KwpNrc;
    fn try_from(data: &'a [u8]) -> Result<Self, KwpNrc> {
        Ok(Self {
            transfer_request_parameter: data,
        })
    }
}
crate::service::impl_payload_conversion!(x35_RequestUploadRequest<'_>);
impl<'a> x35_RequestUploadRequest<'a> {
    fn encode_into(&self, buf: &mut [u8]) -> Result<usize, KwpNrc> {
        crate::encoding::write(buf, &[self.transfer_request_parameter])
    }
}
impl<'a> KwpServiceRequest<'a> for x35_RequestUploadRequest<'a> {}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct x35_RequestUploadResponse<'a> {
    pub transfer_response_parameter: &'a [u8],
}

impl<'a> TryFrom<&'a [u8]> for x35_RequestUploadResponse<'a> {
    type Error = KwpNrc;
    fn try_from(data: &'a [u8]) -> Result<Self, KwpNrc> {
        Ok(Self {
            transfer_response_parameter: data,
        })
    }
}
crate::service::impl_payload_conversion!(x35_RequestUploadResponse<'_>);
impl<'a> x35_RequestUploadResponse<'a> {
    fn encode_into(&self, buf: &mut [u8]) -> Result<usize, KwpNrc> {
        crate::encoding::write(buf, &[self.transfer_response_parameter])
    }
}
impl<'a> KwpServiceResponse<'a> for x35_RequestUploadResponse<'a> {}
