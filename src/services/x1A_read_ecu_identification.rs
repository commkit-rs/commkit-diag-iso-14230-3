use crate::{KwpNrc, KwpService, KwpServiceRequest, KwpServiceResponse};

#[allow(non_camel_case_types)]
pub struct x1A_ReadEcuIdentification;
impl KwpService for x1A_ReadEcuIdentification {
    crate::service::service_conversions!();
    const SID: u8 = 0x1A;
    type Request<'a> = x1A_ReadEcuIdentificationRequest;
    type Response<'a> = x1A_ReadEcuIdentificationResponse<'a>;
    fn matches_response(_request: &Self::Request<'_>, _response: &Self::Response<'_>) -> bool {
        true
    }
}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct x1A_ReadEcuIdentificationRequest {
    pub identification_option: Option<u8>,
}

impl<'a> TryFrom<&'a [u8]> for x1A_ReadEcuIdentificationRequest {
    type Error = KwpNrc;
    fn try_from(data: &'a [u8]) -> Result<Self, KwpNrc> {
        if data.len() > 1 {
            return Err(KwpNrc::INVALID_FORMAT);
        }
        Ok(Self {
            identification_option: data.first().copied(),
        })
    }
}
crate::service::impl_payload_conversion!(x1A_ReadEcuIdentificationRequest);
impl x1A_ReadEcuIdentificationRequest {
    fn encode_into(&self, buf: &mut [u8]) -> Result<usize, KwpNrc> {
        crate::encoding::write(buf, &[self.identification_option.as_slice()])
    }
}
impl<'a> KwpServiceRequest<'a> for x1A_ReadEcuIdentificationRequest {}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct x1A_ReadEcuIdentificationResponse<'a> {
    pub identification_record: &'a [u8],
}

impl<'a> TryFrom<&'a [u8]> for x1A_ReadEcuIdentificationResponse<'a> {
    type Error = KwpNrc;
    fn try_from(data: &'a [u8]) -> Result<Self, KwpNrc> {
        let value = Self {
            identification_record: data,
        };
        value.validate()?;
        Ok(value)
    }
}
crate::service::impl_payload_conversion!(x1A_ReadEcuIdentificationResponse<'_>);
impl<'a> x1A_ReadEcuIdentificationResponse<'a> {
    fn validate(&self) -> Result<(), KwpNrc> {
        if self.identification_record.is_empty() {
            return Err(KwpNrc::INVALID_FORMAT);
        }
        Ok(())
    }
    fn encode_into(&self, buf: &mut [u8]) -> Result<usize, KwpNrc> {
        self.validate()?;
        crate::encoding::write(buf, &[self.identification_record])
    }
}
impl<'a> KwpServiceResponse<'a> for x1A_ReadEcuIdentificationResponse<'a> {}
