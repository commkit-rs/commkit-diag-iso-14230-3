use commkit::Instant;
use commkit_diag::{DiagnosticChannel, Received};
use commkit_diag_iso_14230_3::{services::*, *};

#[derive(Default)]
struct Channel {
    sent: Vec<u8>,
    received: Option<(u8, &'static [u8])>,
}

impl DiagnosticChannel for Channel {
    type RxMetadata = u8;
    type TxMetadata = ();
    type Error = ();
    fn send(&mut self, _: &(), bytes: &[u8]) -> Result<(), ()> {
        self.sent = bytes.to_vec();
        Ok(())
    }
    fn poll_transmit(&mut self, now: Instant) -> Result<Option<Instant>, ()> {
        Ok(Some(now))
    }
    fn poll_receive(&mut self, out: &mut [u8]) -> Result<Option<Received<u8>>, ()> {
        Ok(self.received.take().map(|(metadata, data)| {
            out[..data.len()].copy_from_slice(data);
            Received {
                metadata,
                len: data.len(),
            }
        }))
    }
}

#[test]
fn escape_code_correlates_negative_and_positive_replies() {
    use KwpExchangeEvent::*;
    let now = Instant::from_ticks(100);
    let mut client = KwpClient::new(Default::default());
    let mut channel = Channel::default();
    let mut buf = [0; 8];
    let request = x80_EscapeCode::request_from(&[0x80, 0xa5, 1]).unwrap();
    let mut ex = client
        .start::<x80_EscapeCode, _>(now, request, &mut channel, &(), 1, &mut buf)
        .unwrap();
    assert_eq!(channel.sent, [0x80, 0xa5, 1]);
    for reply in [
        (2, &[0xc0, 0xa5][..]),
        (1, &[0x7f, 0x80, 0x20, 0x31]),
        (1, &[0xc0, 0x20]),
    ] {
        channel.received = Some(reply);
        assert!(matches!(
            ex.poll(now, &mut channel, &mut buf),
            Some(Unmatched { .. })
        ));
    }
    channel.received = Some((1, &[0x7f, 0x80, 0xa5, 0x78]));
    assert_eq!(ex.poll(now, &mut channel, &mut buf), Some(ResponsePending));
    channel.received = Some((1, &[0xc0, 0xa5, 0x99]));
    assert!(matches!(
        ex.poll(now, &mut channel, &mut buf),
        Some(Complete(Ok(KwpResponse::Positive(
            x80_EscapeCodeResponse {
                record_value: [0x99],
                ..
            }
        ))))
    ));
    assert!(ex.poll(now, &mut channel, &mut buf).is_none());
    drop(ex);
    assert!(!client.is_busy());
}

#[test]
fn keep_alive_and_reply_timeout_follow_transmission() {
    let mut client = KwpClient::new(Default::default());
    let mut channel = Channel::default();
    let mut buf = [0; 4];
    let start = Instant::from_ticks(0);
    let due = start + client.config.p3_client;
    let end = due + client.config.p2_client;
    client.set_keep_alive(start, true);
    assert!(
        client
            .poll_keep_alive(start, &mut channel, &(), 1, &mut buf)
            .unwrap()
            .is_none()
    );
    let mut ex = client
        .poll_keep_alive(due, &mut channel, &(), 1, &mut buf)
        .unwrap()
        .unwrap();
    assert_eq!(channel.sent, [0x3e, 2]);
    assert_eq!(
        ex.poll(due, &mut channel, &mut buf),
        Some(KwpExchangeEvent::Waiting)
    );
    assert_eq!(
        ex.poll(end, &mut channel, &mut buf),
        Some(KwpExchangeEvent::Complete(Ok(
            KwpResponse::NoResponseExpected
        )))
    );
    drop(ex);
    let session = x10_StartDiagnosticSession::request_from(&[0x10, 0x81]).unwrap();
    client
        .send_request::<x10_StartDiagnosticSession, _>(end, &session, &mut |write| {
            write(&mut buf).map(|_| ())
        })
        .unwrap();
    assert_eq!(&buf[..2], &[0x10, 0x81]);
    client.request_tx_done(end);
    assert_eq!(
        client
            .poll(end + client.config.p2_client, &mut |_| panic!())
            .unwrap(),
        Some(KwpClientEvent::Timeout { request_sid: 0x10 })
    );
}

struct TesterPresent;
impl KwpRequestHandler<(), ()> for TesterPresent {
    type Service = x3E_TesterPresent;
    fn request_handle(
        &self,
        _: &mut (),
        _: &KwpRequestContext<'_, ()>,
        _: x3E_TesterPresentRequest,
    ) -> HandlerResult<x3E_TesterPresentResponse> {
        HandlerResult::Positive(x3E_TesterPresentResponse)
    }
}
#[test]
fn server_uses_kwp_suppression_and_negative_response_layout() {
    let server = KwpServer::new(&[&TesterPresent]);
    for (request, expected) in [
        (&[0x3e][..], &[0x7e][..]),
        (&[0x3e, 1], &[0x7e]),
        (&[0x3e, 2], &[]),
        (&[0x3e, 0], &[0x7f, 0x3e, 0x12]),
        (&[0x80, 0xa2], &[0x7f, 0x80, 0xa2, 0x11]),
        (&[0x21, 1], &[0x7f, 0x21, 0x11]),
    ] {
        let mut buf = [0; 8];
        let mut len = 0;
        server
            .handle_request(&mut (), request, &(), false, &mut |write| {
                len = write(&mut buf)?;
                Ok(())
            })
            .unwrap();
        assert_eq!(&buf[..len], expected);
    }
}

#[test]
fn variable_records_are_bounded_and_echoes_are_checked() {
    let status = x17_ReadStatusOfDiagnosticTroubleCodes::response_from(&[
        0x57, 2, 0x12, 0x34, 0x11, 0x22, 0x56, 0x78, 0x33, 0x44,
    ])
    .unwrap();
    assert_eq!(
        status.records().unwrap().collect::<Vec<_>>(),
        [(0x1234, &[0x11, 0x22][..]), (0x5678, &[0x33, 0x44][..])]
    );
    assert!(x21_ReadDataByLocalIdentifier::request_from(&[0x21, 0x90, 2, 0]).is_err());
    assert!(x22_ReadDataByCommonIdentifier::request_from(&[0x22, 0x12, 0x34, 4, 8]).is_ok());
    assert!(
        x2C_DynamicallyDefineLocalIdentifier::request_from(&[
            0x2c, 0xf0, 1, 1, 2, 0x41, 1, 3, 3, 2, 0, 1, 2
        ])
        .is_ok()
    );
    assert!(
        x2C_DynamicallyDefineLocalIdentifier::request_from(&[0x2c, 0xf0, 2, 1, 2, 0x41, 1])
            .is_err()
    );
    assert!(x3D_WriteMemoryByAddress::request_from(&[0x3d, 1, 2, 3, 2, 0x44]).is_err());
    assert!(x13_ReadDiagnosticTroubleCodes::response_from(&[0x53, 2, 1, 2]).is_err());
    assert!(x18_ReadDiagnosticTroubleCodesByStatus::response_from(&[0x58, 1, 1, 2, 0x55]).is_ok());
    let req = x23_ReadMemoryByAddress::request_from(&[0x23, 1, 2, 3, 1]).unwrap();
    for (addr, expected) in [(3, true), (4, false)] {
        let pdu = [0x63, 0x42, 1, 2, addr];
        let res = x23_ReadMemoryByAddress::response_from(&pdu).unwrap();
        assert_eq!(
            x23_ReadMemoryByAddress::matches_response(&req, &res),
            expected
        );
    }
}
