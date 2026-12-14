use crate::{KwpNrc, KwpService, KwpServiceRequest, KwpServiceResponse};

#[allow(non_camel_case_types)]
pub struct x21_ReadDataByLocalIdentifier;
impl KwpService for x21_ReadDataByLocalIdentifier {
    crate::service::service_conversions!();
    const SID: u8 = 0x21;
    type Request<'a> = x21_ReadDataByLocalIdentifierRequest;
    type Response<'a> = x21_ReadDataByLocalIdentifierResponse<'a>;
    fn matches_response(request: &Self::Request<'_>, response: &Self::Response<'_>) -> bool {
        request.record_local_identifier == response.record_local_identifier
    }
}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct x21_ReadDataByLocalIdentifierRequest {
    pub record_local_identifier: u8,
    pub transmission: Option<crate::Transmission>,
}

impl<'a> TryFrom<&'a [u8]> for x21_ReadDataByLocalIdentifierRequest {
    type Error = KwpNrc;
    fn try_from(data: &'a [u8]) -> Result<Self, KwpNrc> {
        if data.is_empty() {
            return Err(KwpNrc::INVALID_FORMAT);
        }
        Ok(Self {
            record_local_identifier: data[0],
            transmission: crate::Transmission::parse(&data[1..])?,
        })
    }
}
crate::service::impl_payload_conversion!(x21_ReadDataByLocalIdentifierRequest);
impl x21_ReadDataByLocalIdentifierRequest {
    fn encode_into(&self, buf: &mut [u8]) -> Result<usize, KwpNrc> {
        let mut options = [0; 2];
        crate::encoding::write(
            buf,
            &[
                &[self.record_local_identifier],
                crate::Transmission::encode(self.transmission, &mut options),
            ],
        )
    }
}
impl<'a> KwpServiceRequest<'a> for x21_ReadDataByLocalIdentifierRequest {}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct x21_ReadDataByLocalIdentifierResponse<'a> {
    pub record_local_identifier: u8,
    pub record_value: &'a [u8],
}

impl<'a> TryFrom<&'a [u8]> for x21_ReadDataByLocalIdentifierResponse<'a> {
    type Error = KwpNrc;
    fn try_from(data: &'a [u8]) -> Result<Self, KwpNrc> {
        if data.is_empty() {
            return Err(KwpNrc::INVALID_FORMAT);
        }
        let value = Self {
            record_local_identifier: data[0],
            record_value: &data[1..],
        };
        value.validate()?;
        Ok(value)
    }
}
crate::service::impl_payload_conversion!(x21_ReadDataByLocalIdentifierResponse<'_>);
impl<'a> x21_ReadDataByLocalIdentifierResponse<'a> {
    fn validate(&self) -> Result<(), KwpNrc> {
        if self.record_value.is_empty() {
            return Err(KwpNrc::INVALID_FORMAT);
        }
        Ok(())
    }
    fn encode_into(&self, buf: &mut [u8]) -> Result<usize, KwpNrc> {
        self.validate()?;
        crate::encoding::write(buf, &[&[self.record_local_identifier], self.record_value])
    }
}
impl<'a> KwpServiceResponse<'a> for x21_ReadDataByLocalIdentifierResponse<'a> {}
