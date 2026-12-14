use crate::{KwpNrc, KwpService, KwpServiceRequest, KwpServiceResponse};

#[allow(non_camel_case_types)]
pub struct x17_ReadStatusOfDiagnosticTroubleCodes;
impl KwpService for x17_ReadStatusOfDiagnosticTroubleCodes {
    crate::service::service_conversions!();
    const SID: u8 = 0x17;
    type Request<'a> = x17_ReadStatusOfDiagnosticTroubleCodesRequest<'a>;
    type Response<'a> = x17_ReadStatusOfDiagnosticTroubleCodesResponse<'a>;
    fn matches_response(_request: &Self::Request<'_>, _response: &Self::Response<'_>) -> bool {
        true
    }
}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct x17_ReadStatusOfDiagnosticTroubleCodesRequest<'a> {
    pub group_of_dtc: &'a [u8],
}

impl<'a> TryFrom<&'a [u8]> for x17_ReadStatusOfDiagnosticTroubleCodesRequest<'a> {
    type Error = KwpNrc;
    fn try_from(data: &'a [u8]) -> Result<Self, KwpNrc> {
        Ok(Self { group_of_dtc: data })
    }
}
crate::service::impl_payload_conversion!(x17_ReadStatusOfDiagnosticTroubleCodesRequest<'_>);
impl<'a> x17_ReadStatusOfDiagnosticTroubleCodesRequest<'a> {
    fn encode_into(&self, buf: &mut [u8]) -> Result<usize, KwpNrc> {
        crate::encoding::write(buf, &[self.group_of_dtc])
    }
}
impl<'a> KwpServiceRequest<'a> for x17_ReadStatusOfDiagnosticTroubleCodesRequest<'a> {}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct x17_ReadStatusOfDiagnosticTroubleCodesResponse<'a> {
    pub number_of_dtc: u8,
    pub list_of_dtc_and_status: &'a [u8],
}

impl<'a> TryFrom<&'a [u8]> for x17_ReadStatusOfDiagnosticTroubleCodesResponse<'a> {
    type Error = KwpNrc;
    fn try_from(data: &'a [u8]) -> Result<Self, KwpNrc> {
        if data.is_empty() {
            return Err(KwpNrc::INVALID_FORMAT);
        }
        let value = Self {
            number_of_dtc: data[0],
            list_of_dtc_and_status: &data[1..],
        };
        value.validate()?;
        Ok(value)
    }
}
crate::service::impl_payload_conversion!(x17_ReadStatusOfDiagnosticTroubleCodesResponse<'_>);
impl<'a> x17_ReadStatusOfDiagnosticTroubleCodesResponse<'a> {
    fn validate(&self) -> Result<(), KwpNrc> {
        crate::dtc::status_records(self.number_of_dtc, self.list_of_dtc_and_status).map(|_| ())
    }

    /// Each DTC is followed by the manufacturer's status bytes.
    pub fn records(&self) -> Result<impl ExactSizeIterator<Item = (u16, &'a [u8])>, KwpNrc> {
        crate::dtc::status_records(self.number_of_dtc, self.list_of_dtc_and_status)
    }

    fn encode_into(&self, buf: &mut [u8]) -> Result<usize, KwpNrc> {
        self.validate()?;
        crate::encoding::write(buf, &[&[self.number_of_dtc], self.list_of_dtc_and_status])
    }
}
impl<'a> KwpServiceResponse<'a> for x17_ReadStatusOfDiagnosticTroubleCodesResponse<'a> {}
