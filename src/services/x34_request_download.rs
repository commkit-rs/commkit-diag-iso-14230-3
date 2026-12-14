use crate::{KwpNrc, KwpService, KwpServiceRequest, KwpServiceResponse};

#[allow(non_camel_case_types)]
pub struct x34_RequestDownload;
impl KwpService for x34_RequestDownload {
    crate::service::service_conversions!();
    const SID: u8 = 0x34;
    type Request<'a> = x34_RequestDownloadRequest<'a>;
    type Response<'a> = x34_RequestDownloadResponse<'a>;
    fn matches_response(_request: &Self::Request<'_>, _response: &Self::Response<'_>) -> bool {
        true
    }
}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct x34_RequestDownloadRequest<'a> {
    pub transfer_request_parameter: &'a [u8],
}

impl<'a> TryFrom<&'a [u8]> for x34_RequestDownloadRequest<'a> {
    type Error = KwpNrc;
    fn try_from(data: &'a [u8]) -> Result<Self, KwpNrc> {
        Ok(Self {
            transfer_request_parameter: data,
        })
    }
}
crate::service::impl_payload_conversion!(x34_RequestDownloadRequest<'_>);
impl<'a> x34_RequestDownloadRequest<'a> {
    fn encode_into(&self, buf: &mut [u8]) -> Result<usize, KwpNrc> {
        crate::encoding::write(buf, &[self.transfer_request_parameter])
    }
}
impl<'a> KwpServiceRequest<'a> for x34_RequestDownloadRequest<'a> {}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct x34_RequestDownloadResponse<'a> {
    pub transfer_response_parameter: &'a [u8],
}

impl<'a> TryFrom<&'a [u8]> for x34_RequestDownloadResponse<'a> {
    type Error = KwpNrc;
    fn try_from(data: &'a [u8]) -> Result<Self, KwpNrc> {
        Ok(Self {
            transfer_response_parameter: data,
        })
    }
}
crate::service::impl_payload_conversion!(x34_RequestDownloadResponse<'_>);
impl<'a> x34_RequestDownloadResponse<'a> {
    fn encode_into(&self, buf: &mut [u8]) -> Result<usize, KwpNrc> {
        crate::encoding::write(buf, &[self.transfer_response_parameter])
    }
}
impl<'a> KwpServiceResponse<'a> for x34_RequestDownloadResponse<'a> {}
