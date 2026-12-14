# commkit-diag-iso-14230-3

This crate implements Keyword Protocol 2000 (ISO 14230-3) for [commkit](https://github.com/commkit-rs/commkit). Each service defines typed requests and responses. `KwpClient` sends requests and matches replies, while `KwpServer` dispatches requests to registered handlers.
