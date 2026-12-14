use crate::{KwpNrc, KwpService, KwpServiceRequest, KwpServiceResponse};

#[allow(non_camel_case_types)]
pub struct x31_StartRoutineByLocalIdentifier;
impl KwpService for x31_StartRoutineByLocalIdentifier {
    crate::service::service_conversions!();
    const SID: u8 = 0x31;
    type Request<'a> = x31_StartRoutineByLocalIdentifierRequest<'a>;
    type Response<'a> = x31_StartRoutineByLocalIdentifierResponse<'a>;
    fn matches_response(request: &Self::Request<'_>, response: &Self::Response<'_>) -> bool {
        request.routine_local_identifier == response.routine_local_identifier
    }
}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct x31_StartRoutineByLocalIdentifierRequest<'a> {
    pub routine_local_identifier: u8,
    pub routine_entry_option: &'a [u8],
}

impl<'a> TryFrom<&'a [u8]> for x31_StartRoutineByLocalIdentifierRequest<'a> {
    type Error = KwpNrc;
    fn try_from(data: &'a [u8]) -> Result<Self, KwpNrc> {
        if data.is_empty() {
            return Err(KwpNrc::INVALID_FORMAT);
        }
        Ok(Self {
            routine_local_identifier: data[0],
            routine_entry_option: &data[1..],
        })
    }
}
crate::service::impl_payload_conversion!(x31_StartRoutineByLocalIdentifierRequest<'_>);
impl<'a> x31_StartRoutineByLocalIdentifierRequest<'a> {
    fn encode_into(&self, buf: &mut [u8]) -> Result<usize, KwpNrc> {
        crate::encoding::write(
            buf,
            &[&[self.routine_local_identifier], self.routine_entry_option],
        )
    }
}
impl<'a> KwpServiceRequest<'a> for x31_StartRoutineByLocalIdentifierRequest<'a> {}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct x31_StartRoutineByLocalIdentifierResponse<'a> {
    pub routine_local_identifier: u8,
    pub routine_entry_status: &'a [u8],
}

impl<'a> TryFrom<&'a [u8]> for x31_StartRoutineByLocalIdentifierResponse<'a> {
    type Error = KwpNrc;
    fn try_from(data: &'a [u8]) -> Result<Self, KwpNrc> {
        if data.is_empty() {
            return Err(KwpNrc::INVALID_FORMAT);
        }
        Ok(Self {
            routine_local_identifier: data[0],
            routine_entry_status: &data[1..],
        })
    }
}
crate::service::impl_payload_conversion!(x31_StartRoutineByLocalIdentifierResponse<'_>);
impl<'a> x31_StartRoutineByLocalIdentifierResponse<'a> {
    fn encode_into(&self, buf: &mut [u8]) -> Result<usize, KwpNrc> {
        crate::encoding::write(
            buf,
            &[&[self.routine_local_identifier], self.routine_entry_status],
        )
    }
}
impl<'a> KwpServiceResponse<'a> for x31_StartRoutineByLocalIdentifierResponse<'a> {}
