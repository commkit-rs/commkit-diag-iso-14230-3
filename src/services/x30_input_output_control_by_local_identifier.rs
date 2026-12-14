use crate::{KwpNrc, KwpService, KwpServiceRequest, KwpServiceResponse};

#[allow(non_camel_case_types)]
pub struct x30_InputOutputControlByLocalIdentifier;
impl KwpService for x30_InputOutputControlByLocalIdentifier {
    crate::service::service_conversions!();
    const SID: u8 = 0x30;
    type Request<'a> = x30_InputOutputControlByLocalIdentifierRequest<'a>;
    type Response<'a> = x30_InputOutputControlByLocalIdentifierResponse<'a>;
    fn matches_response(request: &Self::Request<'_>, response: &Self::Response<'_>) -> bool {
        request.input_output_local_identifier == response.input_output_local_identifier
    }
}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct x30_InputOutputControlByLocalIdentifierRequest<'a> {
    pub input_output_local_identifier: u8,
    pub control_option: &'a [u8],
}

impl<'a> TryFrom<&'a [u8]> for x30_InputOutputControlByLocalIdentifierRequest<'a> {
    type Error = KwpNrc;
    fn try_from(data: &'a [u8]) -> Result<Self, KwpNrc> {
        if data.is_empty() {
            return Err(KwpNrc::INVALID_FORMAT);
        }
        Ok(Self {
            input_output_local_identifier: data[0],
            control_option: &data[1..],
        })
    }
}
crate::service::impl_payload_conversion!(x30_InputOutputControlByLocalIdentifierRequest<'_>);
impl<'a> x30_InputOutputControlByLocalIdentifierRequest<'a> {
    fn encode_into(&self, buf: &mut [u8]) -> Result<usize, KwpNrc> {
        crate::encoding::write(
            buf,
            &[&[self.input_output_local_identifier], self.control_option],
        )
    }
}
impl<'a> KwpServiceRequest<'a> for x30_InputOutputControlByLocalIdentifierRequest<'a> {}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct x30_InputOutputControlByLocalIdentifierResponse<'a> {
    pub input_output_local_identifier: u8,
    pub control_status: &'a [u8],
}

impl<'a> TryFrom<&'a [u8]> for x30_InputOutputControlByLocalIdentifierResponse<'a> {
    type Error = KwpNrc;
    fn try_from(data: &'a [u8]) -> Result<Self, KwpNrc> {
        if data.is_empty() {
            return Err(KwpNrc::INVALID_FORMAT);
        }
        Ok(Self {
            input_output_local_identifier: data[0],
            control_status: &data[1..],
        })
    }
}
crate::service::impl_payload_conversion!(x30_InputOutputControlByLocalIdentifierResponse<'_>);
impl<'a> x30_InputOutputControlByLocalIdentifierResponse<'a> {
    fn encode_into(&self, buf: &mut [u8]) -> Result<usize, KwpNrc> {
        crate::encoding::write(
            buf,
            &[&[self.input_output_local_identifier], self.control_status],
        )
    }
}
impl<'a> KwpServiceResponse<'a> for x30_InputOutputControlByLocalIdentifierResponse<'a> {}
