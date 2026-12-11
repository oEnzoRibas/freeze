/// Represents errors that can occur during the selecting process.
#[derive(Debug)]
pub(crate) enum SelectionError {
    InvalidInput,
    SelectionAlreadyActive,
    NoActiveSelection,
    RequestFailed,
    ChannelClosed,
    Cancelled,
}
