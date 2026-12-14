use crate::{KwpNrc, KwpServiceResponse, KwpSid};

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct x7F_NegativeResponse {
    pub request_sid: u8,
    pub manufacturer_service_id: Option<u8>,
    pub nrc: KwpNrc,
}
impl x7F_NegativeResponse {
    pub const SID: u8 = 0x7f;
    pub const fn new(request_sid: u8, nrc: KwpNrc) -> Self {
        Self {
            request_sid,
            manufacturer_service_id: None,
            nrc,
        }
    }
    pub const fn escape(service_id: u8, nrc: KwpNrc) -> Self {
        Self {
            request_sid: KwpSid::ESCAPE_CODE.raw(),
            manufacturer_service_id: Some(service_id),
            nrc,
        }
    }
    pub const fn is_response_pending(&self) -> bool {
        self.nrc.is_response_pending()
    }
    fn encode_into(&self, out: &mut [u8]) -> Result<usize, KwpNrc> {
        if self.nrc.raw() == 0
            || (self.request_sid == 0x80) != self.manufacturer_service_id.is_some()
        {
            return Err(KwpNrc::INVALID_FORMAT);
        }
        crate::encoding::write(
            out,
            &[
                &[self.request_sid],
                self.manufacturer_service_id.as_slice(),
                &[self.nrc.raw()],
            ],
        )
    }
}
impl TryFrom<&[u8]> for x7F_NegativeResponse {
    type Error = KwpNrc;
    fn try_from(data: &[u8]) -> Result<Self, KwpNrc> {
        match *data {
            [0x80, id, nrc] if nrc != 0 => Ok(Self::escape(id, KwpNrc::new(nrc))),
            [sid, nrc] if sid != 0x80 && nrc != 0 => Ok(Self::new(sid, KwpNrc::new(nrc))),
            _ => Err(KwpNrc::INVALID_FORMAT),
        }
    }
}
impl<'a> KwpServiceResponse<'a> for x7F_NegativeResponse {}
crate::service::impl_payload_conversion!(x7F_NegativeResponse);
