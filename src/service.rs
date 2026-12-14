use crate::nrc::KwpNrc;

/// A synchronous writer into caller-owned storage. Used for type-erased dispatch
/// because the standard conversion traits are not dyn-compatible.
pub type KwpEncodeFn<'a> = dyn Fn(&mut [u8]) -> Result<usize, KwpNrc> + 'a;

/// Static representation of a KWP service and its requests/responses.
pub trait KwpService {
    const SID: u8;
    type Request<'a>: KwpServiceRequest<'a>;
    type Response<'a>: KwpServiceResponse<'a>;

    fn request_from(pdu: &[u8]) -> Result<Self::Request<'_>, KwpNrc> {
        Self::Request::try_from(payload(pdu, Self::SID)?)
    }
    fn request_to(request: &Self::Request<'_>, out: &mut [u8]) -> Result<usize, KwpNrc>;
    fn response_from(pdu: &[u8]) -> Result<Self::Response<'_>, KwpNrc> {
        Self::Response::try_from(payload(pdu, crate::positive_response_sid(Self::SID))?)
    }
    fn response_to(response: &Self::Response<'_>, out: &mut [u8]) -> Result<usize, KwpNrc>;

    /// Checks request-specific echoes, including services without echo fields.
    fn matches_response(request: &Self::Request<'_>, response: &Self::Response<'_>) -> bool;
}

pub(crate) fn encode(sid: u8, payload: &KwpEncodeFn<'_>, out: &mut [u8]) -> Result<usize, KwpNrc> {
    let (header, body) = out.split_first_mut().ok_or(KwpNrc::RESPONSE_TOO_LONG)?;
    let len = payload(body)?;
    if len > body.len() {
        return Err(KwpNrc::RESPONSE_TOO_LONG);
    }
    *header = sid;
    Ok(len + 1)
}

fn payload(pdu: &[u8], expected_sid: u8) -> Result<&[u8], KwpNrc> {
    match pdu.split_first() {
        Some((&sid, body)) if sid == expected_sid => Ok(body),
        _ => Err(KwpNrc::INVALID_FORMAT),
    }
}

/// A KWP service request payload (everything after the SID).
pub trait KwpServiceRequest<'a>: TryFrom<&'a [u8], Error = KwpNrc> {
    fn suppresses_response(&self) -> bool {
        false
    }
    /// EscapeCode carries an additional service ID, even in a negative response.
    fn manufacturer_service_id(&self) -> Option<u8> {
        None
    }
}
/// A KWP service positive response payload (everything after the response SID).
pub trait KwpServiceResponse<'a>: TryFrom<&'a [u8], Error = KwpNrc> {}

// The concrete payload remains borrowed and is encoded directly into the
// supplied destination. No heap allocation or full-message temporary.
macro_rules! impl_payload_conversion {
    ($payload:ty) => {
        impl<'buf> TryFrom<(&$payload, &'buf mut [u8])> for $crate::Encoded<'buf> {
            type Error = $crate::KwpNrc;
            fn try_from(
                (payload, buffer): (&$payload, &'buf mut [u8]),
            ) -> Result<Self, Self::Error> {
                let len = payload.encode_into(buffer)?;
                Ok(Self::new(&buffer[..len]))
            }
        }
    };
}
pub(crate) use impl_payload_conversion;

// Concrete conversions resolve here so generic callers of KwpService do not
// need to repeat higher-ranked bounds for every request and response lifetime.
macro_rules! service_conversions {
    () => {
        fn request_to(
            request: &Self::Request<'_>,
            out: &mut [u8],
        ) -> Result<usize, $crate::KwpNrc> {
            $crate::service::encode(
                Self::SID,
                &|body| {
                    let encoded: $crate::Encoded<'_> = (request, body).try_into()?;
                    Ok(encoded.len())
                },
                out,
            )
        }
        fn response_to(
            response: &Self::Response<'_>,
            out: &mut [u8],
        ) -> Result<usize, $crate::KwpNrc> {
            $crate::service::encode(
                $crate::positive_response_sid(Self::SID),
                &|body| {
                    let encoded: $crate::Encoded<'_> = (response, body).try_into()?;
                    Ok(encoded.len())
                },
                out,
            )
        }
    };
}
pub(crate) use service_conversions;
