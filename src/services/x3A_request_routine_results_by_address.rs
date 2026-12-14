use crate::{KwpNrc, KwpService, KwpServiceRequest, KwpServiceResponse};

#[allow(non_camel_case_types)]
pub struct x3A_RequestRoutineResultsByAddress;
impl KwpService for x3A_RequestRoutineResultsByAddress {
    crate::service::service_conversions!();
    const SID: u8 = 0x3A;
    type Request<'a> = x3A_RequestRoutineResultsByAddressRequest;
    type Response<'a> = x3A_RequestRoutineResultsByAddressResponse<'a>;
    fn matches_response(request: &Self::Request<'_>, response: &Self::Response<'_>) -> bool {
        request.routine_address == response.routine_address
    }
}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct x3A_RequestRoutineResultsByAddressRequest {
    pub routine_address: [u8; 3],
}

impl<'a> TryFrom<&'a [u8]> for x3A_RequestRoutineResultsByAddressRequest {
    type Error = KwpNrc;
    fn try_from(data: &'a [u8]) -> Result<Self, KwpNrc> {
        if data.len() != 3 {
            return Err(KwpNrc::INVALID_FORMAT);
        }
        Ok(Self {
            routine_address: [data[0], data[1], data[2]],
        })
    }
}
crate::service::impl_payload_conversion!(x3A_RequestRoutineResultsByAddressRequest);
impl x3A_RequestRoutineResultsByAddressRequest {
    pub const LEN: usize = 3;

    fn encode_into(&self, buf: &mut [u8]) -> Result<usize, KwpNrc> {
        crate::encoding::write(buf, &[&self.routine_address])
    }
}
impl<'a> KwpServiceRequest<'a> for x3A_RequestRoutineResultsByAddressRequest {}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct x3A_RequestRoutineResultsByAddressResponse<'a> {
    pub routine_address: [u8; 3],
    pub routine_results: &'a [u8],
}

impl<'a> TryFrom<&'a [u8]> for x3A_RequestRoutineResultsByAddressResponse<'a> {
    type Error = KwpNrc;
    fn try_from(data: &'a [u8]) -> Result<Self, KwpNrc> {
        if data.len() < 3 {
            return Err(KwpNrc::INVALID_FORMAT);
        }
        Ok(Self {
            routine_address: [data[0], data[1], data[2]],
            routine_results: &data[3..],
        })
    }
}
crate::service::impl_payload_conversion!(x3A_RequestRoutineResultsByAddressResponse<'_>);
impl<'a> x3A_RequestRoutineResultsByAddressResponse<'a> {
    fn encode_into(&self, buf: &mut [u8]) -> Result<usize, KwpNrc> {
        crate::encoding::write(buf, &[&self.routine_address, self.routine_results])
    }
}
impl<'a> KwpServiceResponse<'a> for x3A_RequestRoutineResultsByAddressResponse<'a> {}
