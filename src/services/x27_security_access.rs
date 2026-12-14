use crate::{KwpNrc, KwpService, KwpServiceRequest, KwpServiceResponse};

#[allow(non_camel_case_types)]
pub struct x27_SecurityAccess;
impl KwpService for x27_SecurityAccess {
    crate::service::service_conversions!();
    const SID: u8 = 0x27;
    type Request<'a> = x27_SecurityAccessRequest<'a>;
    type Response<'a> = x27_SecurityAccessResponse<'a>;
    fn matches_response(request: &Self::Request<'_>, response: &Self::Response<'_>) -> bool {
        request.access_mode == response.access_mode
    }
}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct x27_SecurityAccessRequest<'a> {
    pub access_mode: u8,
    pub key: &'a [u8],
}

impl<'a> TryFrom<&'a [u8]> for x27_SecurityAccessRequest<'a> {
    type Error = KwpNrc;
    fn try_from(data: &'a [u8]) -> Result<Self, KwpNrc> {
        if data.is_empty() {
            return Err(KwpNrc::INVALID_FORMAT);
        }
        let value = Self {
            access_mode: data[0],
            key: &data[1..],
        };
        value.validate()?;
        Ok(value)
    }
}
crate::service::impl_payload_conversion!(x27_SecurityAccessRequest<'_>);
impl<'a> x27_SecurityAccessRequest<'a> {
    fn validate(&self) -> Result<(), KwpNrc> {
        if self.access_mode == 0 || (self.access_mode & 1 == 1) != self.key.is_empty() {
            return Err(KwpNrc::INVALID_FORMAT);
        }
        Ok(())
    }
    fn encode_into(&self, buf: &mut [u8]) -> Result<usize, KwpNrc> {
        self.validate()?;
        crate::encoding::write(buf, &[&[self.access_mode], self.key])
    }
}
impl<'a> KwpServiceRequest<'a> for x27_SecurityAccessRequest<'a> {}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct x27_SecurityAccessResponse<'a> {
    pub access_mode: u8,
    pub record: &'a [u8],
}

impl<'a> TryFrom<&'a [u8]> for x27_SecurityAccessResponse<'a> {
    type Error = KwpNrc;
    fn try_from(data: &'a [u8]) -> Result<Self, KwpNrc> {
        if data.is_empty() {
            return Err(KwpNrc::INVALID_FORMAT);
        }
        let value = Self {
            access_mode: data[0],
            record: &data[1..],
        };
        value.validate()?;
        Ok(value)
    }
}
crate::service::impl_payload_conversion!(x27_SecurityAccessResponse<'_>);
impl<'a> x27_SecurityAccessResponse<'a> {
    fn validate(&self) -> Result<(), KwpNrc> {
        match self.access_mode {
            0 => Err(KwpNrc::INVALID_FORMAT),
            mode if mode & 1 == 1 && !self.record.is_empty() => Ok(()),
            mode if mode & 1 == 0 && matches!(self.record, [] | [0x34]) => Ok(()),
            _ => Err(KwpNrc::INVALID_FORMAT),
        }
    }
    fn encode_into(&self, buf: &mut [u8]) -> Result<usize, KwpNrc> {
        self.validate()?;
        crate::encoding::write(buf, &[&[self.access_mode], self.record])
    }
}
impl<'a> KwpServiceResponse<'a> for x27_SecurityAccessResponse<'a> {}
