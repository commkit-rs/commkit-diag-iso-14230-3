use crate::{KwpNrc, KwpService, KwpServiceRequest, KwpServiceResponse};

#[allow(non_camel_case_types)]
pub struct x2C_DynamicallyDefineLocalIdentifier;
impl KwpService for x2C_DynamicallyDefineLocalIdentifier {
    crate::service::service_conversions!();
    const SID: u8 = 0x2C;
    type Request<'a> = x2C_DynamicallyDefineLocalIdentifierRequest<'a>;
    type Response<'a> = x2C_DynamicallyDefineLocalIdentifierResponse;
    fn matches_response(request: &Self::Request<'_>, response: &Self::Response<'_>) -> bool {
        request.dynamic_local_identifier == response.dynamic_local_identifier
    }
}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct x2C_DynamicallyDefineLocalIdentifierRequest<'a> {
    pub dynamic_local_identifier: u8,
    pub definitions: &'a [u8],
}

impl<'a> TryFrom<&'a [u8]> for x2C_DynamicallyDefineLocalIdentifierRequest<'a> {
    type Error = KwpNrc;
    fn try_from(data: &'a [u8]) -> Result<Self, KwpNrc> {
        if data.is_empty() {
            return Err(KwpNrc::INVALID_FORMAT);
        }
        let value = Self {
            dynamic_local_identifier: data[0],
            definitions: &data[1..],
        };
        value.validate()?;
        Ok(value)
    }
}
crate::service::impl_payload_conversion!(x2C_DynamicallyDefineLocalIdentifierRequest<'_>);
impl<'a> x2C_DynamicallyDefineLocalIdentifierRequest<'a> {
    fn validate(&self) -> Result<(), KwpNrc> {
        if self.definitions.is_empty() || !valid_definitions(self.definitions) {
            return Err(KwpNrc::INVALID_FORMAT);
        }
        Ok(())
    }
    fn encode_into(&self, buf: &mut [u8]) -> Result<usize, KwpNrc> {
        self.validate()?;
        crate::encoding::write(buf, &[&[self.dynamic_local_identifier], self.definitions])
    }
}
impl<'a> KwpServiceRequest<'a> for x2C_DynamicallyDefineLocalIdentifierRequest<'a> {}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct x2C_DynamicallyDefineLocalIdentifierResponse {
    pub dynamic_local_identifier: u8,
}

impl<'a> TryFrom<&'a [u8]> for x2C_DynamicallyDefineLocalIdentifierResponse {
    type Error = KwpNrc;
    fn try_from(data: &'a [u8]) -> Result<Self, KwpNrc> {
        if data.len() != 1 {
            return Err(KwpNrc::INVALID_FORMAT);
        }
        Ok(Self {
            dynamic_local_identifier: data[0],
        })
    }
}
crate::service::impl_payload_conversion!(x2C_DynamicallyDefineLocalIdentifierResponse);
impl x2C_DynamicallyDefineLocalIdentifierResponse {
    pub const LEN: usize = 1;

    fn encode_into(&self, buf: &mut [u8]) -> Result<usize, KwpNrc> {
        crate::encoding::write(buf, &[&[self.dynamic_local_identifier]])
    }
}
impl<'a> KwpServiceResponse<'a> for x2C_DynamicallyDefineLocalIdentifierResponse {}

// A definition includes mode, destination position, size and a source.
// Local sources occupy five bytes in total, common and memory sources six.
fn valid_definitions(mut data: &[u8]) -> bool {
    if matches!(data, [4] | [0x80..=0xff, ..]) {
        return true;
    }
    while let Some(&mode) = data.first() {
        let size = match mode {
            1 => 5,
            2 | 3 => 6,
            _ => return false,
        };
        let Some(rest) = data.get(size..) else {
            return false;
        };
        data = rest;
    }
    true
}
