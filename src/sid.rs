/// KWP SID
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KwpSid(u8);

impl KwpSid {
    pub const fn new(raw: u8) -> Self {
        Self(raw)
    }

    pub const fn raw(self) -> u8 {
        self.0
    }

    pub const START_DIAGNOSTIC_SESSION: Self = Self(0x10);
    pub const ECU_RESET: Self = Self(0x11);
    pub const READ_FREEZE_FRAME_DATA: Self = Self(0x12);
    pub const READ_DIAGNOSTIC_TROUBLE_CODES: Self = Self(0x13);
    pub const CLEAR_DIAGNOSTIC_INFORMATION: Self = Self(0x14);
    pub const READ_STATUS_OF_DIAGNOSTIC_TROUBLE_CODES: Self = Self(0x17);
    pub const READ_DIAGNOSTIC_TROUBLE_CODES_BY_STATUS: Self = Self(0x18);
    pub const READ_ECU_IDENTIFICATION: Self = Self(0x1A);
    pub const STOP_DIAGNOSTIC_SESSION: Self = Self(0x20);
    pub const READ_DATA_BY_LOCAL_IDENTIFIER: Self = Self(0x21);
    pub const READ_DATA_BY_COMMON_IDENTIFIER: Self = Self(0x22);
    pub const READ_MEMORY_BY_ADDRESS: Self = Self(0x23);
    pub const SET_DATA_RATES: Self = Self(0x26);
    pub const SECURITY_ACCESS: Self = Self(0x27);
    pub const DYNAMICALLY_DEFINE_LOCAL_IDENTIFIER: Self = Self(0x2C);
    pub const WRITE_DATA_BY_COMMON_IDENTIFIER: Self = Self(0x2E);
    pub const INPUT_OUTPUT_CONTROL_BY_COMMON_IDENTIFIER: Self = Self(0x2F);
    pub const INPUT_OUTPUT_CONTROL_BY_LOCAL_IDENTIFIER: Self = Self(0x30);
    pub const START_ROUTINE_BY_LOCAL_IDENTIFIER: Self = Self(0x31);
    pub const STOP_ROUTINE_BY_LOCAL_IDENTIFIER: Self = Self(0x32);
    pub const REQUEST_ROUTINE_RESULTS_BY_LOCAL_IDENTIFIER: Self = Self(0x33);
    pub const REQUEST_DOWNLOAD: Self = Self(0x34);
    pub const REQUEST_UPLOAD: Self = Self(0x35);
    pub const TRANSFER_DATA: Self = Self(0x36);
    pub const REQUEST_TRANSFER_EXIT: Self = Self(0x37);
    pub const START_ROUTINE_BY_ADDRESS: Self = Self(0x38);
    pub const STOP_ROUTINE_BY_ADDRESS: Self = Self(0x39);
    pub const REQUEST_ROUTINE_RESULTS_BY_ADDRESS: Self = Self(0x3A);
    pub const WRITE_DATA_BY_LOCAL_IDENTIFIER: Self = Self(0x3B);
    pub const WRITE_MEMORY_BY_ADDRESS: Self = Self(0x3D);
    pub const TESTER_PRESENT: Self = Self(0x3E);
    pub const ESCAPE_CODE: Self = Self(0x80);
    pub const NEGATIVE_RESPONSE: Self = Self(0x7F);
}
