use crate::{KwpNrc, KwpService, KwpServiceRequest, KwpServiceResponse};

#[allow(non_camel_case_types)]
pub struct x3D_WriteMemoryByAddress;
impl KwpService for x3D_WriteMemoryByAddress {
    crate::service::service_conversions!();
    const SID: u8 = 0x3D;
    type Request<'a> = x3D_WriteMemoryByAddressRequest<'a>;
    type Response<'a> = x3D_WriteMemoryByAddressResponse;
    fn matches_response(request: &Self::Request<'_>, response: &Self::Response<'_>) -> bool {
        response
            .memory_address
            .is_none_or(|address| address == request.memory_address)
    }
}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct x3D_WriteMemoryByAddressRequest<'a> {
    pub memory_address: [u8; 3],
    pub memory_size: u8,
    pub record_value: &'a [u8],
}

impl<'a> TryFrom<&'a [u8]> for x3D_WriteMemoryByAddressRequest<'a> {
    type Error = KwpNrc;
    fn try_from(data: &'a [u8]) -> Result<Self, KwpNrc> {
        if data.len() < 4 {
            return Err(KwpNrc::INVALID_FORMAT);
        }
        let value = Self {
            memory_address: [data[0], data[1], data[2]],
            memory_size: data[3],
            record_value: &data[4..],
        };
        value.validate()?;
        Ok(value)
    }
}
crate::service::impl_payload_conversion!(x3D_WriteMemoryByAddressRequest<'_>);
impl<'a> x3D_WriteMemoryByAddressRequest<'a> {
    fn validate(&self) -> Result<(), KwpNrc> {
        if self.record_value.is_empty() || self.memory_size as usize != self.record_value.len() {
            return Err(KwpNrc::INVALID_FORMAT);
        }
        Ok(())
    }
    fn encode_into(&self, buf: &mut [u8]) -> Result<usize, KwpNrc> {
        self.validate()?;
        crate::encoding::write(
            buf,
            &[&self.memory_address, &[self.memory_size], self.record_value],
        )
    }
}
impl<'a> KwpServiceRequest<'a> for x3D_WriteMemoryByAddressRequest<'a> {}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct x3D_WriteMemoryByAddressResponse {
    pub memory_address: Option<[u8; 3]>,
}

impl<'a> TryFrom<&'a [u8]> for x3D_WriteMemoryByAddressResponse {
    type Error = KwpNrc;
    fn try_from(data: &'a [u8]) -> Result<Self, KwpNrc> {
        if !matches!(data.len(), 0 | 3) {
            return Err(KwpNrc::INVALID_FORMAT);
        }
        Ok(Self {
            memory_address: if data.is_empty() {
                None
            } else {
                Some([data[0], data[1], data[2]])
            },
        })
    }
}
crate::service::impl_payload_conversion!(x3D_WriteMemoryByAddressResponse);
impl x3D_WriteMemoryByAddressResponse {
    fn encode_into(&self, buf: &mut [u8]) -> Result<usize, KwpNrc> {
        crate::encoding::write(
            buf,
            &[self
                .memory_address
                .as_ref()
                .map_or(&[][..], |a| a.as_slice())],
        )
    }
}
impl<'a> KwpServiceResponse<'a> for x3D_WriteMemoryByAddressResponse {}
