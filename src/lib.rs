#![no_std]

mod channel;
mod client;
mod dtc;
mod encoding;
mod exchange;
mod message;
mod nrc;
mod server;
mod service;
mod sid;
mod transmission;

pub mod services;

pub use channel::{KwpIoError, KwpServerChannel};
pub use client::{KwpClient, KwpClientConfig, KwpClientError, KwpClientEvent};
pub use encoding::Encoded;
pub use exchange::{
    KwpExchange, KwpExchangeEvent, KwpKeepAlive, KwpOutcome, KwpResponse, KwpStartError,
};
pub use message::KwpMessage;
pub use message::{ResponseEnvelope, classify_response};
pub use nrc::KwpNrc;
pub use server::{
    DispatchResult, HandlerResult, KwpRequestContext, KwpRequestHandler, KwpSendFn, KwpServer,
    KwpServerEntry, KwpServerOutcome, KwpServerTable, positive_response_sid,
};
pub use service::{KwpEncodeFn, KwpService, KwpServiceRequest, KwpServiceResponse};
pub use sid::KwpSid;
pub use transmission::{Transmission, TransmissionMode};

pub const KWP_PROTOCOL_POSITIVE_RESPONSE_SID_OFFSET: u8 = 0x40;
