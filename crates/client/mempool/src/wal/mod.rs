//! Write-Ahead Log for transaction persistence.

mod entry;
pub use entry::{TraceId, WalEntry};

mod writer;
pub use writer::WalWriter;

mod reader;
pub use reader::WalReader;
