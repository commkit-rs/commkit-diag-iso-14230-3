use crate::{KwpNrc, KwpService, KwpServiceRequest, KwpServiceResponse};

#[allow(non_camel_case_types)]
pub struct x14_ClearDiagnosticInformation;
impl KwpService for x14_ClearDiagnosticInformation {
    crate::service::service_conversions!();
    const SID: u8 = 0x14;
    type Request<'a> = x14_ClearDiagnosticInformationRequest<'a>;
    type Response<'a> = x14_ClearDiagnosticInformationResponse<'a>;
    fn matches_response(request: &Self::Request<'_>, response: &Self::Response<'_>) -> bool {
        request.group == response.group
    }
}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct x14_ClearDiagnosticInformationRequest<'a> {
    pub group: &'a [u8],
}

impl<'a> TryFrom<&'a [u8]> for x14_ClearDiagnosticInformationRequest<'a> {
    type Error = KwpNrc;
    fn try_from(data: &'a [u8]) -> Result<Self, KwpNrc> {
        Ok(Self { group: data })
    }
}
crate::service::impl_payload_conversion!(x14_ClearDiagnosticInformationRequest<'_>);
impl<'a> x14_ClearDiagnosticInformationRequest<'a> {
    fn encode_into(&self, buf: &mut [u8]) -> Result<usize, KwpNrc> {
        crate::encoding::write(buf, &[self.group])
    }
}
impl<'a> KwpServiceRequest<'a> for x14_ClearDiagnosticInformationRequest<'a> {}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct x14_ClearDiagnosticInformationResponse<'a> {
    pub group: &'a [u8],
}

impl<'a> TryFrom<&'a [u8]> for x14_ClearDiagnosticInformationResponse<'a> {
    type Error = KwpNrc;
    fn try_from(data: &'a [u8]) -> Result<Self, KwpNrc> {
        Ok(Self { group: data })
    }
}
crate::service::impl_payload_conversion!(x14_ClearDiagnosticInformationResponse<'_>);
impl<'a> x14_ClearDiagnosticInformationResponse<'a> {
    fn encode_into(&self, buf: &mut [u8]) -> Result<usize, KwpNrc> {
        crate::encoding::write(buf, &[self.group])
    }
}
impl<'a> KwpServiceResponse<'a> for x14_ClearDiagnosticInformationResponse<'a> {}
