use crate::{KwpNrc, KwpService, KwpServiceRequest, KwpServiceResponse};

#[allow(non_camel_case_types)]
pub struct x38_StartRoutineByAddress;
impl KwpService for x38_StartRoutineByAddress {
    crate::service::service_conversions!();
    const SID: u8 = 0x38;
    type Request<'a> = x38_StartRoutineByAddressRequest<'a>;
    type Response<'a> = x38_StartRoutineByAddressResponse<'a>;
    fn matches_response(request: &Self::Request<'_>, response: &Self::Response<'_>) -> bool {
        request.routine_address == response.routine_address
    }
}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct x38_StartRoutineByAddressRequest<'a> {
    pub routine_address: [u8; 3],
    pub routine_entry_option: &'a [u8],
}

impl<'a> TryFrom<&'a [u8]> for x38_StartRoutineByAddressRequest<'a> {
    type Error = KwpNrc;
    fn try_from(data: &'a [u8]) -> Result<Self, KwpNrc> {
        if data.len() < 3 {
            return Err(KwpNrc::INVALID_FORMAT);
        }
        Ok(Self {
            routine_address: [data[0], data[1], data[2]],
            routine_entry_option: &data[3..],
        })
    }
}
crate::service::impl_payload_conversion!(x38_StartRoutineByAddressRequest<'_>);
impl<'a> x38_StartRoutineByAddressRequest<'a> {
    fn encode_into(&self, buf: &mut [u8]) -> Result<usize, KwpNrc> {
        crate::encoding::write(buf, &[&self.routine_address, self.routine_entry_option])
    }
}
impl<'a> KwpServiceRequest<'a> for x38_StartRoutineByAddressRequest<'a> {}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct x38_StartRoutineByAddressResponse<'a> {
    pub routine_address: [u8; 3],
    pub routine_entry_status: &'a [u8],
}

impl<'a> TryFrom<&'a [u8]> for x38_StartRoutineByAddressResponse<'a> {
    type Error = KwpNrc;
    fn try_from(data: &'a [u8]) -> Result<Self, KwpNrc> {
        if data.len() < 3 {
            return Err(KwpNrc::INVALID_FORMAT);
        }
        Ok(Self {
            routine_address: [data[0], data[1], data[2]],
            routine_entry_status: &data[3..],
        })
    }
}
crate::service::impl_payload_conversion!(x38_StartRoutineByAddressResponse<'_>);
impl<'a> x38_StartRoutineByAddressResponse<'a> {
    fn encode_into(&self, buf: &mut [u8]) -> Result<usize, KwpNrc> {
        crate::encoding::write(buf, &[&self.routine_address, self.routine_entry_status])
    }
}
impl<'a> KwpServiceResponse<'a> for x38_StartRoutineByAddressResponse<'a> {}
