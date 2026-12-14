use crate::{KwpNrc, KwpService, KwpServiceRequest, KwpServiceResponse};

#[allow(non_camel_case_types)]
pub struct x18_ReadDiagnosticTroubleCodesByStatus;
impl KwpService for x18_ReadDiagnosticTroubleCodesByStatus {
    crate::service::service_conversions!();
    const SID: u8 = 0x18;
    type Request<'a> = x18_ReadDiagnosticTroubleCodesByStatusRequest<'a>;
    type Response<'a> = x18_ReadDiagnosticTroubleCodesByStatusResponse<'a>;
    fn matches_response(_request: &Self::Request<'_>, _response: &Self::Response<'_>) -> bool {
        true
    }
}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct x18_ReadDiagnosticTroubleCodesByStatusRequest<'a> {
    pub status_and_group: &'a [u8],
}

impl<'a> TryFrom<&'a [u8]> for x18_ReadDiagnosticTroubleCodesByStatusRequest<'a> {
    type Error = KwpNrc;
    fn try_from(data: &'a [u8]) -> Result<Self, KwpNrc> {
        let value = Self {
            status_and_group: data,
        };
        value.validate()?;
        Ok(value)
    }
}
crate::service::impl_payload_conversion!(x18_ReadDiagnosticTroubleCodesByStatusRequest<'_>);
impl<'a> x18_ReadDiagnosticTroubleCodesByStatusRequest<'a> {
    fn validate(&self) -> Result<(), KwpNrc> {
        if self.status_and_group.is_empty() {
            return Err(KwpNrc::INVALID_FORMAT);
        }
        Ok(())
    }
    fn encode_into(&self, buf: &mut [u8]) -> Result<usize, KwpNrc> {
        self.validate()?;
        crate::encoding::write(buf, &[self.status_and_group])
    }
}
impl<'a> KwpServiceRequest<'a> for x18_ReadDiagnosticTroubleCodesByStatusRequest<'a> {}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct x18_ReadDiagnosticTroubleCodesByStatusResponse<'a> {
    pub number_of_dtc: u8,
    pub list_of_dtc_and_status: &'a [u8],
}

impl<'a> TryFrom<&'a [u8]> for x18_ReadDiagnosticTroubleCodesByStatusResponse<'a> {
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
crate::service::impl_payload_conversion!(x18_ReadDiagnosticTroubleCodesByStatusResponse<'_>);
impl<'a> x18_ReadDiagnosticTroubleCodesByStatusResponse<'a> {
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
impl<'a> KwpServiceResponse<'a> for x18_ReadDiagnosticTroubleCodesByStatusResponse<'a> {}
