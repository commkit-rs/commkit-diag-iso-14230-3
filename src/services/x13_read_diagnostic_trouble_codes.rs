use crate::{KwpNrc, KwpService, KwpServiceRequest, KwpServiceResponse};

#[allow(non_camel_case_types)]
pub struct x13_ReadDiagnosticTroubleCodes;
impl KwpService for x13_ReadDiagnosticTroubleCodes {
    crate::service::service_conversions!();
    const SID: u8 = 0x13;
    type Request<'a> = x13_ReadDiagnosticTroubleCodesRequest<'a>;
    type Response<'a> = x13_ReadDiagnosticTroubleCodesResponse<'a>;
    fn matches_response(_request: &Self::Request<'_>, _response: &Self::Response<'_>) -> bool {
        true
    }
}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct x13_ReadDiagnosticTroubleCodesRequest<'a> {
    pub group_of_dtc: &'a [u8],
}

impl<'a> TryFrom<&'a [u8]> for x13_ReadDiagnosticTroubleCodesRequest<'a> {
    type Error = KwpNrc;
    fn try_from(data: &'a [u8]) -> Result<Self, KwpNrc> {
        Ok(Self { group_of_dtc: data })
    }
}
crate::service::impl_payload_conversion!(x13_ReadDiagnosticTroubleCodesRequest<'_>);
impl<'a> x13_ReadDiagnosticTroubleCodesRequest<'a> {
    fn encode_into(&self, buf: &mut [u8]) -> Result<usize, KwpNrc> {
        crate::encoding::write(buf, &[self.group_of_dtc])
    }
}
impl<'a> KwpServiceRequest<'a> for x13_ReadDiagnosticTroubleCodesRequest<'a> {}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct x13_ReadDiagnosticTroubleCodesResponse<'a> {
    pub number_of_dtc: u8,
    pub list_of_dtc: &'a [u8],
}

impl<'a> TryFrom<&'a [u8]> for x13_ReadDiagnosticTroubleCodesResponse<'a> {
    type Error = KwpNrc;
    fn try_from(data: &'a [u8]) -> Result<Self, KwpNrc> {
        if data.is_empty() {
            return Err(KwpNrc::INVALID_FORMAT);
        }
        let value = Self {
            number_of_dtc: data[0],
            list_of_dtc: &data[1..],
        };
        value.validate()?;
        Ok(value)
    }
}
crate::service::impl_payload_conversion!(x13_ReadDiagnosticTroubleCodesResponse<'_>);
impl<'a> x13_ReadDiagnosticTroubleCodesResponse<'a> {
    fn validate(&self) -> Result<(), KwpNrc> {
        if self.list_of_dtc.len() != usize::from(self.number_of_dtc) * 2 {
            return Err(KwpNrc::INVALID_FORMAT);
        }
        Ok(())
    }
    fn encode_into(&self, buf: &mut [u8]) -> Result<usize, KwpNrc> {
        self.validate()?;
        crate::encoding::write(buf, &[&[self.number_of_dtc], self.list_of_dtc])
    }
}
impl<'a> KwpServiceResponse<'a> for x13_ReadDiagnosticTroubleCodesResponse<'a> {}
