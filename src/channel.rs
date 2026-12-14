use crate::KwpEncodeFn;
use crate::{KwpNrc, KwpSendFn, KwpServer, KwpServerOutcome, KwpServerTable};
use commkit_diag::DiagnosticChannel;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KwpIoError<E> {
    Transport(E),
    LinkControl(commkit::LinkControlError),
    Encode(KwpNrc),
    InvalidMessageLength,
}

/// Stateless I/O adapter. The application retains any deferred reply route and
/// explicitly sends later replies through its channel.
pub struct KwpServerChannel<'t, C, Caller> {
    server: KwpServer<'t, C, Caller>,
    caller: Caller,
}
impl<'t, C, Caller> KwpServerChannel<'t, C, Caller> {
    pub const fn new(table: &'t KwpServerTable<'t, C, Caller>, caller: Caller) -> Self {
        Self {
            server: KwpServer::new(table),
            caller,
        }
    }
    pub fn caller(&self) -> &Caller {
        &self.caller
    }
    pub fn poll<D: DiagnosticChannel>(
        &self,
        ctx: &mut C,
        channel: &mut D,
        rx: &mut [u8],
        tx: &mut [u8],
        route: impl FnOnce(D::RxMetadata) -> Option<(D::TxMetadata, bool)>,
    ) -> Result<Option<KwpServerOutcome>, KwpIoError<D::Error>> {
        let Some(message) = channel.poll_receive(rx).map_err(KwpIoError::Transport)? else {
            return Ok(None);
        };
        let request = rx
            .get(..message.len)
            .ok_or(KwpIoError::InvalidMessageLength)?;
        let Some((destination, functional)) = route(message.metadata) else {
            return Ok(Some(KwpServerOutcome::Ignored));
        };
        let mut send_error = None;
        let mut send = |encode: &KwpEncodeFn<'_>| {
            let len = encode(tx)?;
            let pdu = tx.get(..len).ok_or(KwpNrc::RESPONSE_TOO_LONG)?;
            channel.send(&destination, pdu).map_err(|error| {
                send_error = Some(error);
                KwpNrc::GENERAL_REJECT
            })
        };
        let result = self.server.handle_request(
            ctx,
            request,
            &self.caller,
            functional,
            &mut (&mut send as &mut KwpSendFn<'_>),
        );
        match send_error {
            Some(error) => Err(KwpIoError::Transport(error)),
            None => result.map(Some).map_err(KwpIoError::Encode),
        }
    }
}
