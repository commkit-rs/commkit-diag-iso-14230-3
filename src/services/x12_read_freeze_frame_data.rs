use crate::{KwpNrc, KwpService, KwpServiceRequest, KwpServiceResponse};

#[allow(non_camel_case_types)]
pub struct x12_ReadFreezeFrameData;
impl KwpService for x12_ReadFreezeFrameData {
    crate::service::service_conversions!();
    const SID: u8 = 0x12;
    type Request<'a> = x12_ReadFreezeFrameDataRequest<'a>;
    type Response<'a> = x12_ReadFreezeFrameDataResponse<'a>;
    fn matches_response(request: &Self::Request<'_>, response: &Self::Response<'_>) -> bool {
        request.freeze_frame_number == response.freeze_frame_number
    }
}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct x12_ReadFreezeFrameDataRequest<'a> {
    pub freeze_frame_number: u8,
    pub selector: &'a [u8],
}

impl<'a> TryFrom<&'a [u8]> for x12_ReadFreezeFrameDataRequest<'a> {
    type Error = KwpNrc;
    fn try_from(data: &'a [u8]) -> Result<Self, KwpNrc> {
        if data.is_empty() {
            return Err(KwpNrc::INVALID_FORMAT);
        }
        let value = Self {
            freeze_frame_number: data[0],
            selector: &data[1..],
        };
        value.validate()?;
        Ok(value)
    }
}
crate::service::impl_payload_conversion!(x12_ReadFreezeFrameDataRequest<'_>);
impl<'a> x12_ReadFreezeFrameDataRequest<'a> {
    fn validate(&self) -> Result<(), KwpNrc> {
        if !matches!(
            self.selector,
            [] | [0, 0] | [1, _] | [2, _, _] | [3, _, _, _] | [4 | 0x80..=0xff, _, ..]
        ) {
            return Err(KwpNrc::INVALID_FORMAT);
        }
        Ok(())
    }
    fn encode_into(&self, buf: &mut [u8]) -> Result<usize, KwpNrc> {
        self.validate()?;
        crate::encoding::write(buf, &[&[self.freeze_frame_number], self.selector])
    }
}
impl<'a> KwpServiceRequest<'a> for x12_ReadFreezeFrameDataRequest<'a> {}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct x12_ReadFreezeFrameDataResponse<'a> {
    pub freeze_frame_number: u8,
    pub freeze_frame_data: &'a [u8],
}

impl<'a> TryFrom<&'a [u8]> for x12_ReadFreezeFrameDataResponse<'a> {
    type Error = KwpNrc;
    fn try_from(data: &'a [u8]) -> Result<Self, KwpNrc> {
        if data.is_empty() {
            return Err(KwpNrc::INVALID_FORMAT);
        }
        let value = Self {
            freeze_frame_number: data[0],
            freeze_frame_data: &data[1..],
        };
        value.validate()?;
        Ok(value)
    }
}
crate::service::impl_payload_conversion!(x12_ReadFreezeFrameDataResponse<'_>);
impl<'a> x12_ReadFreezeFrameDataResponse<'a> {
    fn validate(&self) -> Result<(), KwpNrc> {
        if self.freeze_frame_data.is_empty() {
            return Err(KwpNrc::INVALID_FORMAT);
        }
        Ok(())
    }
    fn encode_into(&self, buf: &mut [u8]) -> Result<usize, KwpNrc> {
        self.validate()?;
        crate::encoding::write(buf, &[&[self.freeze_frame_number], self.freeze_frame_data])
    }
}
impl<'a> KwpServiceResponse<'a> for x12_ReadFreezeFrameDataResponse<'a> {}
