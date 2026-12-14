use crate::{KwpNrc, KwpService, KwpServiceRequest, KwpServiceResponse};

#[allow(non_camel_case_types)]
pub struct x39_StopRoutineByAddress;
impl KwpService for x39_StopRoutineByAddress {
    crate::service::service_conversions!();
    const SID: u8 = 0x39;
    type Request<'a> = x39_StopRoutineByAddressRequest<'a>;
    type Response<'a> = x39_StopRoutineByAddressResponse<'a>;
    fn matches_response(request: &Self::Request<'_>, response: &Self::Response<'_>) -> bool {
        request.routine_address == response.routine_address
    }
}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct x39_StopRoutineByAddressRequest<'a> {
    pub routine_address: [u8; 3],
    pub routine_exit_option: &'a [u8],
}

impl<'a> TryFrom<&'a [u8]> for x39_StopRoutineByAddressRequest<'a> {
    type Error = KwpNrc;
    fn try_from(data: &'a [u8]) -> Result<Self, KwpNrc> {
        if data.len() < 3 {
            return Err(KwpNrc::INVALID_FORMAT);
        }
        Ok(Self {
            routine_address: [data[0], data[1], data[2]],
            routine_exit_option: &data[3..],
        })
    }
}
crate::service::impl_payload_conversion!(x39_StopRoutineByAddressRequest<'_>);
impl<'a> x39_StopRoutineByAddressRequest<'a> {
    fn encode_into(&self, buf: &mut [u8]) -> Result<usize, KwpNrc> {
        crate::encoding::write(buf, &[&self.routine_address, self.routine_exit_option])
    }
}
impl<'a> KwpServiceRequest<'a> for x39_StopRoutineByAddressRequest<'a> {}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct x39_StopRoutineByAddressResponse<'a> {
    pub routine_address: [u8; 3],
    pub routine_exit_status: &'a [u8],
}

impl<'a> TryFrom<&'a [u8]> for x39_StopRoutineByAddressResponse<'a> {
    type Error = KwpNrc;
    fn try_from(data: &'a [u8]) -> Result<Self, KwpNrc> {
        if data.len() < 3 {
            return Err(KwpNrc::INVALID_FORMAT);
        }
        Ok(Self {
            routine_address: [data[0], data[1], data[2]],
            routine_exit_status: &data[3..],
        })
    }
}
crate::service::impl_payload_conversion!(x39_StopRoutineByAddressResponse<'_>);
impl<'a> x39_StopRoutineByAddressResponse<'a> {
    fn encode_into(&self, buf: &mut [u8]) -> Result<usize, KwpNrc> {
        crate::encoding::write(buf, &[&self.routine_address, self.routine_exit_status])
    }
}
impl<'a> KwpServiceResponse<'a> for x39_StopRoutineByAddressResponse<'a> {}
