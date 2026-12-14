use crate::{KwpNrc, KwpService, KwpServiceRequest, KwpServiceResponse};

#[allow(non_camel_case_types)]
pub struct x2E_WriteDataByCommonIdentifier;
impl KwpService for x2E_WriteDataByCommonIdentifier {
    crate::service::service_conversions!();
    const SID: u8 = 0x2E;
    type Request<'a> = x2E_WriteDataByCommonIdentifierRequest<'a>;
    type Response<'a> = x2E_WriteDataByCommonIdentifierResponse;
    fn matches_response(request: &Self::Request<'_>, response: &Self::Response<'_>) -> bool {
        request.record_common_identifier == response.record_common_identifier
    }
}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct x2E_WriteDataByCommonIdentifierRequest<'a> {
    pub record_common_identifier: u16,
    pub record_value: &'a [u8],
}

impl<'a> TryFrom<&'a [u8]> for x2E_WriteDataByCommonIdentifierRequest<'a> {
    type Error = KwpNrc;
    fn try_from(data: &'a [u8]) -> Result<Self, KwpNrc> {
        if data.len() < 2 {
            return Err(KwpNrc::INVALID_FORMAT);
        }
        let value = Self {
            record_common_identifier: u16::from_be_bytes([data[0], data[1]]),
            record_value: &data[2..],
        };
        value.validate()?;
        Ok(value)
    }
}
crate::service::impl_payload_conversion!(x2E_WriteDataByCommonIdentifierRequest<'_>);
impl<'a> x2E_WriteDataByCommonIdentifierRequest<'a> {
    fn validate(&self) -> Result<(), KwpNrc> {
        if self.record_value.is_empty() {
            return Err(KwpNrc::INVALID_FORMAT);
        }
        Ok(())
    }
    fn encode_into(&self, buf: &mut [u8]) -> Result<usize, KwpNrc> {
        self.validate()?;
        crate::encoding::write(
            buf,
            &[
                &self.record_common_identifier.to_be_bytes(),
                self.record_value,
            ],
        )
    }
}
impl<'a> KwpServiceRequest<'a> for x2E_WriteDataByCommonIdentifierRequest<'a> {}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct x2E_WriteDataByCommonIdentifierResponse {
    pub record_common_identifier: u16,
}

impl<'a> TryFrom<&'a [u8]> for x2E_WriteDataByCommonIdentifierResponse {
    type Error = KwpNrc;
    fn try_from(data: &'a [u8]) -> Result<Self, KwpNrc> {
        if data.len() != 2 {
            return Err(KwpNrc::INVALID_FORMAT);
        }
        Ok(Self {
            record_common_identifier: u16::from_be_bytes([data[0], data[1]]),
        })
    }
}
crate::service::impl_payload_conversion!(x2E_WriteDataByCommonIdentifierResponse);
impl x2E_WriteDataByCommonIdentifierResponse {
    pub const LEN: usize = 2;

    fn encode_into(&self, buf: &mut [u8]) -> Result<usize, KwpNrc> {
        crate::encoding::write(buf, &[&self.record_common_identifier.to_be_bytes()])
    }
}
impl<'a> KwpServiceResponse<'a> for x2E_WriteDataByCommonIdentifierResponse {}
