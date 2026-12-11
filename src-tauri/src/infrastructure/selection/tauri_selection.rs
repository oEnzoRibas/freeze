// tauri_selection

use {
    crate::{
        application::ports::selection::SelectionPort,
        domain::{
            capture::target::CaptureTarget, selection::error::SelectionError,
        },
    },
    futures::channel::oneshot,
    std::sync::{Arc, Mutex},
};

pub(crate) struct SelectionState {
    pending:
        Mutex<Option<oneshot::Sender<Result<CaptureTarget, SelectionError>>>>,
}

impl SelectionState {
    pub(crate) fn new() -> Self {
        Self {
            pending: Mutex::new(None),
        }
    }

    /// # Description
    /// Creates an request and provides a receptor to wait the response.
    /// Must ensure that there is no other active Selection
    /// Creates an oneShot Channel and returns its Receiver keeping the Sender in pending
    pub(crate) fn begin(
        &self,
    ) -> Result<
        oneshot::Receiver<Result<CaptureTarget, SelectionError>>,
        SelectionError,
    > {
        let (sender, reciever) = oneshot::channel();

        let mut pending =
            self.pending.lock().map_err(|_| SelectionError::RequestFailed)?;

        if pending.is_some() {
            return Err(SelectionError::SelectionAlreadyActive);
        }

        *pending = Some(sender);

        Ok(reciever)
    }

    // /// # Description
    // /// Sends the Selection Result
    // fn complete(&target: CaptureTarget) {}

    // /// # Description
    // /// Sends the result of the abortion
    // fn cancel() {}
}

/// # Description:
///
///  TauriSelection has this main responsabilities:
/// - Initiate the selection request
/// - Wait for frontend response to the request
/// - Free the request state once responded, either if it was succesful or has failled
///
pub struct TauriSelection {
    state: Arc<SelectionState>,
}

impl TauriSelection {
    pub(crate) fn new(state: Arc<SelectionState>) -> Self {
        Self {
            state,
        }
    }
}

// impl SelectionPort for TauriSelection {
//     async fn select(&self) -> Result<CaptureTarget, SelectionError> {}
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn begin_creates_a_selection_request() {
        let state = SelectionState::new();

        let receiver = state.begin();

        assert!(receiver.is_ok());
    }

    #[test]
    fn begin_rejects_a_second_active_selection() {
        let state = SelectionState::new();

        let first = state.begin();
        let second = state.begin();

        assert!(first.is_ok());
        assert!(matches!(second, Err(SelectionError::SelectionAlreadyActive)));
    }
}
