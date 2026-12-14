use crate::{KwpNrc, KwpService, KwpServiceRequest, KwpServiceResponse};

#[allow(non_camel_case_types)]
pub struct x32_StopRoutineByLocalIdentifier;
impl KwpService for x32_StopRoutineByLocalIdentifier {
    crate::service::service_conversions!();
    const SID: u8 = 0x32;
    type Request<'a> = x32_StopRoutineByLocalIdentifierRequest<'a>;
    type Response<'a> = x32_StopRoutineByLocalIdentifierResponse<'a>;
    fn matches_response(request: &Self::Request<'_>, response: &Self::Response<'_>) -> bool {
        request.routine_local_identifier == response.routine_local_identifier
    }
}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct x32_StopRoutineByLocalIdentifierRequest<'a> {
    pub routine_local_identifier: u8,
    pub routine_exit_option: &'a [u8],
}

impl<'a> TryFrom<&'a [u8]> for x32_StopRoutineByLocalIdentifierRequest<'a> {
    type Error = KwpNrc;
    fn try_from(data: &'a [u8]) -> Result<Self, KwpNrc> {
        if data.is_empty() {
            return Err(KwpNrc::INVALID_FORMAT);
        }
        Ok(Self {
            routine_local_identifier: data[0],
            routine_exit_option: &data[1..],
        })
    }
}
crate::service::impl_payload_conversion!(x32_StopRoutineByLocalIdentifierRequest<'_>);
impl<'a> x32_StopRoutineByLocalIdentifierRequest<'a> {
    fn encode_into(&self, buf: &mut [u8]) -> Result<usize, KwpNrc> {
        crate::encoding::write(
            buf,
            &[&[self.routine_local_identifier], self.routine_exit_option],
        )
    }
}
impl<'a> KwpServiceRequest<'a> for x32_StopRoutineByLocalIdentifierRequest<'a> {}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct x32_StopRoutineByLocalIdentifierResponse<'a> {
    pub routine_local_identifier: u8,
    pub routine_exit_status: &'a [u8],
}

impl<'a> TryFrom<&'a [u8]> for x32_StopRoutineByLocalIdentifierResponse<'a> {
    type Error = KwpNrc;
    fn try_from(data: &'a [u8]) -> Result<Self, KwpNrc> {
        if data.is_empty() {
            return Err(KwpNrc::INVALID_FORMAT);
        }
        Ok(Self {
            routine_local_identifier: data[0],
            routine_exit_status: &data[1..],
        })
    }
}
crate::service::impl_payload_conversion!(x32_StopRoutineByLocalIdentifierResponse<'_>);
impl<'a> x32_StopRoutineByLocalIdentifierResponse<'a> {
    fn encode_into(&self, buf: &mut [u8]) -> Result<usize, KwpNrc> {
        crate::encoding::write(
            buf,
            &[&[self.routine_local_identifier], self.routine_exit_status],
        )
    }
}
impl<'a> KwpServiceResponse<'a> for x32_StopRoutineByLocalIdentifierResponse<'a> {}
