use crate::{KwpNrc, KwpService, KwpServiceRequest, KwpServiceResponse};

#[allow(non_camel_case_types)]
pub struct x33_RequestRoutineResultsByLocalIdentifier;
impl KwpService for x33_RequestRoutineResultsByLocalIdentifier {
    crate::service::service_conversions!();
    const SID: u8 = 0x33;
    type Request<'a> = x33_RequestRoutineResultsByLocalIdentifierRequest;
    type Response<'a> = x33_RequestRoutineResultsByLocalIdentifierResponse<'a>;
    fn matches_response(request: &Self::Request<'_>, response: &Self::Response<'_>) -> bool {
        request.routine_local_identifier == response.routine_local_identifier
    }
}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct x33_RequestRoutineResultsByLocalIdentifierRequest {
    pub routine_local_identifier: u8,
}

impl<'a> TryFrom<&'a [u8]> for x33_RequestRoutineResultsByLocalIdentifierRequest {
    type Error = KwpNrc;
    fn try_from(data: &'a [u8]) -> Result<Self, KwpNrc> {
        if data.len() != 1 {
            return Err(KwpNrc::INVALID_FORMAT);
        }
        Ok(Self {
            routine_local_identifier: data[0],
        })
    }
}
crate::service::impl_payload_conversion!(x33_RequestRoutineResultsByLocalIdentifierRequest);
impl x33_RequestRoutineResultsByLocalIdentifierRequest {
    pub const LEN: usize = 1;

    fn encode_into(&self, buf: &mut [u8]) -> Result<usize, KwpNrc> {
        crate::encoding::write(buf, &[&[self.routine_local_identifier]])
    }
}
impl<'a> KwpServiceRequest<'a> for x33_RequestRoutineResultsByLocalIdentifierRequest {}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct x33_RequestRoutineResultsByLocalIdentifierResponse<'a> {
    pub routine_local_identifier: u8,
    pub routine_results: &'a [u8],
}

impl<'a> TryFrom<&'a [u8]> for x33_RequestRoutineResultsByLocalIdentifierResponse<'a> {
    type Error = KwpNrc;
    fn try_from(data: &'a [u8]) -> Result<Self, KwpNrc> {
        if data.is_empty() {
            return Err(KwpNrc::INVALID_FORMAT);
        }
        Ok(Self {
            routine_local_identifier: data[0],
            routine_results: &data[1..],
        })
    }
}
crate::service::impl_payload_conversion!(x33_RequestRoutineResultsByLocalIdentifierResponse<'_>);
impl<'a> x33_RequestRoutineResultsByLocalIdentifierResponse<'a> {
    fn encode_into(&self, buf: &mut [u8]) -> Result<usize, KwpNrc> {
        crate::encoding::write(
            buf,
            &[&[self.routine_local_identifier], self.routine_results],
        )
    }
}
impl<'a> KwpServiceResponse<'a> for x33_RequestRoutineResultsByLocalIdentifierResponse<'a> {}
