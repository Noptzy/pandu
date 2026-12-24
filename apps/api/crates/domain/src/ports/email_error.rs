use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum EmailError {
    #[error("layanan email tidak bisa dijangkau")]
    Unreachable,
    #[error("layanan email menolak pengiriman")]
    Rejected,
    #[error("pengiriman email melewati batas waktu")]
    TimedOut,
}
