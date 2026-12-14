use crate::{KwpNrc, KwpService, KwpServiceRequest, KwpServiceResponse};

#[allow(non_camel_case_types)]
pub struct x23_ReadMemoryByAddress;
impl KwpService for x23_ReadMemoryByAddress {
    crate::service::service_conversions!();
    const SID: u8 = 0x23;
    type Request<'a> = x23_ReadMemoryByAddressRequest;
    type Response<'a> = x23_ReadMemoryByAddressResponse<'a>;
    fn matches_response(request: &Self::Request<'_>, response: &Self::Response<'_>) -> bool {
        let n = usize::from(request.memory_size);
        response.record_value.len() == n
            || (response.record_value.len() == n + 3
                && response.record_value[n..] == request.memory_address)
    }
}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct x23_ReadMemoryByAddressRequest {
    pub memory_address: [u8; 3],
    pub memory_size: u8,
    pub transmission: Option<crate::Transmission>,
}

impl<'a> TryFrom<&'a [u8]> for x23_ReadMemoryByAddressRequest {
    type Error = KwpNrc;
    fn try_from(data: &'a [u8]) -> Result<Self, KwpNrc> {
        if data.len() < 4 {
            return Err(KwpNrc::INVALID_FORMAT);
        }
        let value = Self {
            memory_address: [data[0], data[1], data[2]],
            memory_size: data[3],
            transmission: crate::Transmission::parse(&data[4..])?,
        };
        value.validate()?;
        Ok(value)
    }
}
crate::service::impl_payload_conversion!(x23_ReadMemoryByAddressRequest);
impl x23_ReadMemoryByAddressRequest {
    fn validate(&self) -> Result<(), KwpNrc> {
        if self.memory_size == 0 {
            return Err(KwpNrc::INVALID_FORMAT);
        }
        Ok(())
    }
    fn encode_into(&self, buf: &mut [u8]) -> Result<usize, KwpNrc> {
        self.validate()?;
        let mut options = [0; 2];
        crate::encoding::write(
            buf,
            &[
                &self.memory_address,
                &[self.memory_size],
                crate::Transmission::encode(self.transmission, &mut options),
            ],
        )
    }
}
impl<'a> KwpServiceRequest<'a> for x23_ReadMemoryByAddressRequest {}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct x23_ReadMemoryByAddressResponse<'a> {
    pub record_value: &'a [u8],
}

impl<'a> TryFrom<&'a [u8]> for x23_ReadMemoryByAddressResponse<'a> {
    type Error = KwpNrc;
    fn try_from(data: &'a [u8]) -> Result<Self, KwpNrc> {
        let value = Self { record_value: data };
        value.validate()?;
        Ok(value)
    }
}
crate::service::impl_payload_conversion!(x23_ReadMemoryByAddressResponse<'_>);
impl<'a> x23_ReadMemoryByAddressResponse<'a> {
    fn validate(&self) -> Result<(), KwpNrc> {
        if self.record_value.is_empty() {
            return Err(KwpNrc::INVALID_FORMAT);
        }
        Ok(())
    }
    fn encode_into(&self, buf: &mut [u8]) -> Result<usize, KwpNrc> {
        self.validate()?;
        crate::encoding::write(buf, &[self.record_value])
    }
}
impl<'a> KwpServiceResponse<'a> for x23_ReadMemoryByAddressResponse<'a> {}
