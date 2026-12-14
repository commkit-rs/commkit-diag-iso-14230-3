use crate::{KwpNrc, KwpService, KwpServiceRequest, KwpServiceResponse};

#[allow(non_camel_case_types)]
pub struct x22_ReadDataByCommonIdentifier;
impl KwpService for x22_ReadDataByCommonIdentifier {
    crate::service::service_conversions!();
    const SID: u8 = 0x22;
    type Request<'a> = x22_ReadDataByCommonIdentifierRequest;
    type Response<'a> = x22_ReadDataByCommonIdentifierResponse<'a>;
    fn matches_response(request: &Self::Request<'_>, response: &Self::Response<'_>) -> bool {
        request.record_common_identifier == response.record_common_identifier
    }
}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct x22_ReadDataByCommonIdentifierRequest {
    pub record_common_identifier: u16,
    pub transmission: Option<crate::Transmission>,
}

impl<'a> TryFrom<&'a [u8]> for x22_ReadDataByCommonIdentifierRequest {
    type Error = KwpNrc;
    fn try_from(data: &'a [u8]) -> Result<Self, KwpNrc> {
        if data.len() < 2 {
            return Err(KwpNrc::INVALID_FORMAT);
        }
        Ok(Self {
            record_common_identifier: u16::from_be_bytes([data[0], data[1]]),
            transmission: crate::Transmission::parse(&data[2..])?,
        })
    }
}
crate::service::impl_payload_conversion!(x22_ReadDataByCommonIdentifierRequest);
impl x22_ReadDataByCommonIdentifierRequest {
    fn encode_into(&self, buf: &mut [u8]) -> Result<usize, KwpNrc> {
        let mut options = [0; 2];
        crate::encoding::write(
            buf,
            &[
                &self.record_common_identifier.to_be_bytes(),
                crate::Transmission::encode(self.transmission, &mut options),
            ],
        )
    }
}
impl<'a> KwpServiceRequest<'a> for x22_ReadDataByCommonIdentifierRequest {}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct x22_ReadDataByCommonIdentifierResponse<'a> {
    pub record_common_identifier: u16,
    pub record_value: &'a [u8],
}

impl<'a> TryFrom<&'a [u8]> for x22_ReadDataByCommonIdentifierResponse<'a> {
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
crate::service::impl_payload_conversion!(x22_ReadDataByCommonIdentifierResponse<'_>);
impl<'a> x22_ReadDataByCommonIdentifierResponse<'a> {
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
impl<'a> KwpServiceResponse<'a> for x22_ReadDataByCommonIdentifierResponse<'a> {}
