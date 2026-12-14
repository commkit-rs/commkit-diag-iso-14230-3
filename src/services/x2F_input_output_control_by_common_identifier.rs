use crate::{KwpNrc, KwpService, KwpServiceRequest, KwpServiceResponse};

#[allow(non_camel_case_types)]
pub struct x2F_InputOutputControlByCommonIdentifier;
impl KwpService for x2F_InputOutputControlByCommonIdentifier {
    crate::service::service_conversions!();
    const SID: u8 = 0x2F;
    type Request<'a> = x2F_InputOutputControlByCommonIdentifierRequest<'a>;
    type Response<'a> = x2F_InputOutputControlByCommonIdentifierResponse<'a>;
    fn matches_response(request: &Self::Request<'_>, response: &Self::Response<'_>) -> bool {
        request.input_output_common_identifier == response.input_output_common_identifier
    }
}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct x2F_InputOutputControlByCommonIdentifierRequest<'a> {
    pub input_output_common_identifier: u16,
    pub control_option: &'a [u8],
}

impl<'a> TryFrom<&'a [u8]> for x2F_InputOutputControlByCommonIdentifierRequest<'a> {
    type Error = KwpNrc;
    fn try_from(data: &'a [u8]) -> Result<Self, KwpNrc> {
        if data.len() < 2 {
            return Err(KwpNrc::INVALID_FORMAT);
        }
        Ok(Self {
            input_output_common_identifier: u16::from_be_bytes([data[0], data[1]]),
            control_option: &data[2..],
        })
    }
}
crate::service::impl_payload_conversion!(x2F_InputOutputControlByCommonIdentifierRequest<'_>);
impl<'a> x2F_InputOutputControlByCommonIdentifierRequest<'a> {
    fn encode_into(&self, buf: &mut [u8]) -> Result<usize, KwpNrc> {
        crate::encoding::write(
            buf,
            &[
                &self.input_output_common_identifier.to_be_bytes(),
                self.control_option,
            ],
        )
    }
}
impl<'a> KwpServiceRequest<'a> for x2F_InputOutputControlByCommonIdentifierRequest<'a> {}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct x2F_InputOutputControlByCommonIdentifierResponse<'a> {
    pub input_output_common_identifier: u16,
    pub control_status: &'a [u8],
}

impl<'a> TryFrom<&'a [u8]> for x2F_InputOutputControlByCommonIdentifierResponse<'a> {
    type Error = KwpNrc;
    fn try_from(data: &'a [u8]) -> Result<Self, KwpNrc> {
        if data.len() < 2 {
            return Err(KwpNrc::INVALID_FORMAT);
        }
        Ok(Self {
            input_output_common_identifier: u16::from_be_bytes([data[0], data[1]]),
            control_status: &data[2..],
        })
    }
}
crate::service::impl_payload_conversion!(x2F_InputOutputControlByCommonIdentifierResponse<'_>);
impl<'a> x2F_InputOutputControlByCommonIdentifierResponse<'a> {
    fn encode_into(&self, buf: &mut [u8]) -> Result<usize, KwpNrc> {
        crate::encoding::write(
            buf,
            &[
                &self.input_output_common_identifier.to_be_bytes(),
                self.control_status,
            ],
        )
    }
}
impl<'a> KwpServiceResponse<'a> for x2F_InputOutputControlByCommonIdentifierResponse<'a> {}
