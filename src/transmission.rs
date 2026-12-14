use crate::KwpNrc;

/// Transmission mode shared by local/common identifier and memory reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum TransmissionMode {
    Single = 1,
    Slow,
    Medium,
    Fast,
    Stop,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Transmission {
    pub mode: TransmissionMode,
    pub max_responses: Option<core::num::NonZeroU8>,
}

impl Transmission {
    pub(crate) fn parse(data: &[u8]) -> Result<Option<Self>, KwpNrc> {
        let Some((&mode, rest)) = data.split_first() else {
            return Ok(None);
        };
        let mode = match mode {
            1 => TransmissionMode::Single,
            2 => TransmissionMode::Slow,
            3 => TransmissionMode::Medium,
            4 => TransmissionMode::Fast,
            5 => TransmissionMode::Stop,
            _ => return Err(KwpNrc::REQUEST_OUT_OF_RANGE),
        };
        let max_responses = match rest {
            [] => None,
            [n] => Some(core::num::NonZeroU8::new(*n).ok_or(KwpNrc::REQUEST_OUT_OF_RANGE)?),
            _ => return Err(KwpNrc::INVALID_FORMAT),
        };
        Ok(Some(Self {
            mode,
            max_responses,
        }))
    }
    pub(crate) fn encode(value: Option<Self>, out: &mut [u8; 2]) -> &[u8] {
        let Some(t) = value else { return &[] };
        out[0] = t.mode as u8;
        if let Some(n) = t.max_responses {
            out[1] = n.get();
            out
        } else {
            &out[..1]
        }
    }
}
