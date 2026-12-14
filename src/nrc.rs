/// ISO 14230-3 table 8. Manufacturer-specific codes retain their original value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KwpNrc(u8);

impl KwpNrc {
    pub const fn new(raw: u8) -> Self {
        Self(raw)
    }
    pub const fn raw(self) -> u8 {
        self.0
    }
    pub const fn suppress_for_functional(self) -> bool {
        self.0 == Self::SERVICE_NOT_SUPPORTED.0
    }
    pub const fn is_response_pending(self) -> bool {
        self.0 == Self::REQUEST_CORRECTLY_RECEIVED_RESPONSE_PENDING.0
    }

    pub const GENERAL_REJECT: Self = Self(0x10);
    pub const SERVICE_NOT_SUPPORTED: Self = Self(0x11);
    pub const SUB_FUNCTION_NOT_SUPPORTED_INVALID_FORMAT: Self = Self(0x12);
    pub const INVALID_FORMAT: Self = Self::SUB_FUNCTION_NOT_SUPPORTED_INVALID_FORMAT;
    pub const BUSY_REPEAT_REQUEST: Self = Self(0x21);
    pub const CONDITIONS_NOT_CORRECT_OR_REQUEST_SEQUENCE_ERROR: Self = Self(0x22);
    pub const ROUTINE_NOT_COMPLETE: Self = Self(0x23);
    pub const REQUEST_OUT_OF_RANGE: Self = Self(0x31);
    pub const SECURITY_ACCESS_DENIED: Self = Self(0x33);
    pub const INVALID_KEY: Self = Self(0x35);
    pub const EXCEED_NUMBER_OF_ATTEMPTS: Self = Self(0x36);
    pub const REQUIRED_TIME_DELAY_NOT_EXPIRED: Self = Self(0x37);
    pub const DOWNLOAD_NOT_ACCEPTED: Self = Self(0x40);
    pub const IMPROPER_DOWNLOAD_TYPE: Self = Self(0x41);
    pub const CANNOT_DOWNLOAD_TO_SPECIFIED_ADDRESS: Self = Self(0x42);
    pub const CANNOT_DOWNLOAD_NUMBER_OF_BYTES_REQUESTED: Self = Self(0x43);
    pub const UPLOAD_NOT_ACCEPTED: Self = Self(0x50);
    pub const IMPROPER_UPLOAD_TYPE: Self = Self(0x51);
    pub const CANNOT_UPLOAD_FROM_SPECIFIED_ADDRESS: Self = Self(0x52);
    pub const CANNOT_UPLOAD_NUMBER_OF_BYTES_REQUESTED: Self = Self(0x53);
    pub const TRANSFER_SUSPENDED: Self = Self(0x71);
    pub const TRANSFER_ABORTED: Self = Self(0x72);
    pub const ILLEGAL_ADDRESS_IN_BLOCK_TRANSFER: Self = Self(0x74);
    pub const ILLEGAL_BYTE_COUNT_IN_BLOCK_TRANSFER: Self = Self(0x75);
    pub const ILLEGAL_BLOCK_TRANSFER_TYPE: Self = Self(0x76);
    pub const BLOCK_TRANSFER_DATA_CHECKSUM_ERROR: Self = Self(0x77);
    pub const REQUEST_CORRECTLY_RECEIVED_RESPONSE_PENDING: Self = Self(0x78);
    pub const INCORRECT_BYTE_COUNT_DURING_BLOCK_TRANSFER: Self = Self(0x79);

    /// Local capacity error. KWP has no dedicated wire code for an oversized reply.
    pub const RESPONSE_TOO_LONG: Self = Self::GENERAL_REJECT;
}
