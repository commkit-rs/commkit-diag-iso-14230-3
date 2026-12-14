use commkit_diag_iso_14230_3::{KwpNrc, KwpService, services::*};
fn roundtrip<S: KwpService>(request: &[u8], reply: &[u8]) {
    let mut buf = [0xA5; 64];
    let req = S::request_from(request).unwrap();
    let res = S::response_from(reply).unwrap();
    assert!(S::matches_response(&req, &res));
    assert_eq!(
        S::request_to(&req, &mut buf[..request.len() - 1]),
        Err(KwpNrc::RESPONSE_TOO_LONG)
    );
    assert_eq!(
        S::response_to(&res, &mut buf[..reply.len() - 1]),
        Err(KwpNrc::RESPONSE_TOO_LONG)
    );
    assert_eq!(buf, [0xA5; 64]);
    let n = S::request_to(&req, &mut buf).unwrap();
    assert_eq!(&buf[..n], request);
    let n = S::response_to(&res, &mut buf).unwrap();
    assert_eq!(&buf[..n], reply);
    assert!(S::request_from(reply).is_err());
    assert!(S::response_from(request).is_err());
}

#[test]
fn service_pdus() {
    roundtrip::<x10_StartDiagnosticSession>(&[0x10, 0x81], &[0x50]);
    roundtrip::<x3E_TesterPresent>(&[0x3e], &[0x7e]);
    roundtrip::<x21_ReadDataByLocalIdentifier>(&[0x21, 0x90, 2, 3], &[0x61, 0x90, 0x41]);
    roundtrip::<x36_TransferData>(&[0x36, 0x91, 0x22], &[0x76, 0x42]);
    roundtrip::<x10_StartDiagnosticSession>(&[0x10, 0x81], &[0x50, 0x81]);
    roundtrip::<x11_EcuReset>(&[0x11, 0x01], &[0x51]);
    roundtrip::<x12_ReadFreezeFrameData>(&[0x12, 0x01], &[0x52, 0x01, 0x00]);
    roundtrip::<x13_ReadDiagnosticTroubleCodes>(&[0x13], &[0x53, 0x00]);
    roundtrip::<x14_ClearDiagnosticInformation>(&[0x14], &[0x54]);
    roundtrip::<x17_ReadStatusOfDiagnosticTroubleCodes>(&[0x17], &[0x57, 0x00]);
    roundtrip::<x18_ReadDiagnosticTroubleCodesByStatus>(&[0x18, 0xFF], &[0x58, 0x00]);
    roundtrip::<x1A_ReadEcuIdentification>(&[0x1A, 0x80], &[0x5A, 0x80, 0x41]);
    roundtrip::<x20_StopDiagnosticSession>(&[0x20], &[0x60]);
    roundtrip::<x21_ReadDataByLocalIdentifier>(&[0x21, 0x01], &[0x61, 0x01, 0x42]);
    roundtrip::<x22_ReadDataByCommonIdentifier>(&[0x22, 0x69, 0x6A], &[0x62, 0x69, 0x6A, 0x42]);
    roundtrip::<x23_ReadMemoryByAddress>(&[0x23, 0x00, 0x00, 0x00, 0x01], &[0x63, 0x42]);
    roundtrip::<x26_SetDataRates>(&[0x26, 0xFF, 0xFF, 0xFF], &[0x66]);
    roundtrip::<x27_SecurityAccess>(&[0x27, 0x01], &[0x67, 0x01, 0x12, 0x34]);
    roundtrip::<x2C_DynamicallyDefineLocalIdentifier>(&[0x2C, 0xF0, 0x04], &[0x6C, 0xF0]);
    roundtrip::<x2E_WriteDataByCommonIdentifier>(&[0x2E, 0x69, 0x69, 0x00], &[0x6E, 0x69, 0x69]);
    roundtrip::<x2F_InputOutputControlByCommonIdentifier>(&[0x2F, 0x00, 0x01], &[0x6F, 0x00, 0x01]);
    roundtrip::<x30_InputOutputControlByLocalIdentifier>(&[0x30, 0x01], &[0x70, 0x01]);
    roundtrip::<x31_StartRoutineByLocalIdentifier>(&[0x31, 0x01], &[0x71, 0x01]);
    roundtrip::<x32_StopRoutineByLocalIdentifier>(&[0x32, 0x01], &[0x72, 0x01]);
    roundtrip::<x33_RequestRoutineResultsByLocalIdentifier>(&[0x33, 0x01], &[0x73, 0x01, 0x00]);
    roundtrip::<x34_RequestDownload>(&[0x34], &[0x74]);
    roundtrip::<x35_RequestUpload>(&[0x35], &[0x75]);
    roundtrip::<x36_TransferData>(&[0x36], &[0x76]);
    roundtrip::<x37_RequestTransferExit>(&[0x37], &[0x77]);
    roundtrip::<x38_StartRoutineByAddress>(&[0x38, 0x00, 0x00, 0x01], &[0x78, 0x00, 0x00, 0x01]);
    roundtrip::<x39_StopRoutineByAddress>(&[0x39, 0x00, 0x00, 0x01], &[0x79, 0x00, 0x00, 0x01]);
    roundtrip::<x3A_RequestRoutineResultsByAddress>(
        &[0x3A, 0x00, 0x00, 0x01],
        &[0x7A, 0x00, 0x00, 0x01, 0x00],
    );
    roundtrip::<x3B_WriteDataByLocalIdentifier>(&[0x3B, 0x01, 0x00], &[0x7B, 0x01]);
    roundtrip::<x3D_WriteMemoryByAddress>(
        &[0x3D, 0x00, 0x00, 0x00, 0x01, 0x00],
        &[0x7D, 0x00, 0x00, 0x00],
    );
    roundtrip::<x3E_TesterPresent>(&[0x3E, 0x01], &[0x7E]);
    roundtrip::<x80_EscapeCode>(&[0x80, 0x01], &[0xC0, 0x01, 0x42]);
}
