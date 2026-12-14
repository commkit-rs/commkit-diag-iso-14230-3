use commkit::{Message, MessageBuffer};

use crate::nrc::KwpNrc;
use crate::positive_response_sid;
use crate::services::x7F_NegativeResponse;

pub(crate) enum ResponseEnvelope<'a> {
    Positive(&'a [u8]),
    Negative(KwpNrc),
    Unmatched,
    Malformed,
}

pub(crate) fn classify_response(
    sid: u8,
    manufacturer: Option<u8>,
    pdu: &[u8],
) -> ResponseEnvelope<'_> {
    if pdu.starts_with(&[x7F_NegativeResponse::SID, sid]) {
        return match x7F_NegativeResponse::try_from(&pdu[1..]) {
            Ok(negative) if negative.manufacturer_service_id != manufacturer => {
                ResponseEnvelope::Unmatched
            }
            Ok(negative) => ResponseEnvelope::Negative(negative.nrc),
            Err(_) => ResponseEnvelope::Malformed,
        };
    }
    if let Some((&response_sid, payload)) = pdu.split_first()
        && response_sid != x7F_NegativeResponse::SID
        && response_sid == positive_response_sid(sid)
    {
        if let Some(expected) = manufacturer {
            match payload.first() {
                None => return ResponseEnvelope::Malformed,
                Some(id) if *id != expected => return ResponseEnvelope::Unmatched,
                _ => {}
            }
        }
        return ResponseEnvelope::Positive(payload);
    }
    ResponseEnvelope::Unmatched
}

pub struct KwpMessage<M: Message> {
    inner: M,
}

impl<M: Message> KwpMessage<M> {
    pub fn parse(inner: M) -> Result<Self, KwpNrc> {
        if inner.as_bytes().is_empty() {
            return Err(KwpNrc::INVALID_FORMAT);
        }
        Ok(Self { inner })
    }

    /// Builds directly in owned or borrowed message storage. Capacity errors leave
    /// the existing payload intact; no scratch message or implicit truncation.
    pub fn build(mut inner: M, sid: u8, payload: &[u8]) -> Result<Self, KwpNrc>
    where
        M: MessageBuffer,
    {
        let len = payload
            .len()
            .checked_add(1)
            .ok_or(KwpNrc::RESPONSE_TOO_LONG)?;
        if inner.capacity() < len {
            return Err(KwpNrc::RESPONSE_TOO_LONG);
        }
        inner.storage_mut()[0] = sid;
        inner.storage_mut()[1..len].copy_from_slice(payload);
        inner.set_len(len).map_err(|_| KwpNrc::RESPONSE_TOO_LONG)?;
        Ok(Self { inner })
    }

    pub fn service_id(&self) -> u8 {
        self.inner.as_bytes()[0]
    }

    /// The bytes after the SID.
    pub fn payload(&self) -> &[u8] {
        &self.inner.as_bytes()[1..]
    }

    pub fn into_inner(self) -> M {
        self.inner
    }
}
