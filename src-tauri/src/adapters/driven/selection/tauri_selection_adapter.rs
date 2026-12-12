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
    tauri::Emitter,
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

    /// # Description
    /// Sends the Selection Result
    pub(crate) fn complete(
        &self,
        target: CaptureTarget,
    ) -> Result<(), SelectionError> {
        let sender = {
            let mut pending = self
                .pending
                .lock()
                .map_err(|_| SelectionError::RequestFailed)?;

            pending.take().ok_or(SelectionError::NoActiveSelection)?
        };

        sender.send(Ok(target)).map_err(|_| SelectionError::RequestFailed)?;

        Ok(())
    }

    /// # Description
    /// Sends the cancellation result.
    pub(crate) fn cancel(&self) -> Result<(), SelectionError> {
        let sender = {
            let mut pending = self
                .pending
                .lock()
                .map_err(|_| SelectionError::RequestFailed)?;

            pending.take().ok_or(SelectionError::NoActiveSelection)?
        };
        sender
            .send(Err(SelectionError::Cancelled))
            .map_err(|_| SelectionError::RequestFailed)?;
        Ok(())
    }
}

/// # Description:
///
///  TauriSelection has this main responsabilities:
/// - Initiate the selection request
/// - Wait for frontend response to the request
/// - Free the request state once responded, either if it was succesful or has failled
///
pub struct TauriSelectionAdapter {
    state: Arc<SelectionState>,
    app_handle: tauri::AppHandle,
}

impl TauriSelectionAdapter {
    pub(crate) fn new(
        state: Arc<SelectionState>,
        app_handle: tauri::AppHandle,
    ) -> Self {
        Self {
            state,
            app_handle,
        }
    }
}

impl SelectionPort for TauriSelectionAdapter {
    async fn select(&self) -> Result<CaptureTarget, SelectionError> {
        let receiver = self.state.begin()?;

        self.app_handle.emit("selection-request", ()).map_err(|_| {
            let _ = self.state.cancel();
            SelectionError::RequestFailed
        })?;

        receiver.await.map_err(|_| SelectionError::RequestFailed)?
    }
}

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

    #[test]
    fn complete_sends_the_selection_result() {
        let state = SelectionState::new();

        let receiver = state.begin().unwrap();

        let target = CaptureTarget::Screen(1);

        let result = state.complete(target);

        assert!(result.is_ok());

        let received = futures::executor::block_on(receiver).unwrap();

        assert!(matches!(received, Ok(CaptureTarget::Screen(1))))
    }

    #[test]
    fn complete_releases_the_pending_request() {
        let state = SelectionState::new();

        let _receiver = state.begin().unwrap();

        state.complete(CaptureTarget::Screen(1)).unwrap();

        let second = state.begin();

        assert!(second.is_ok());
    }

    #[test]
    fn cancel_sends_the_cancellation_error() {
        let state = SelectionState::new();

        let receiver = state.begin().unwrap();

        state.cancel().unwrap();

        let received = futures::executor::block_on(receiver).unwrap();

        assert!(matches!(received, Err(SelectionError::Cancelled)))
    }

    #[test]
    fn cancel_releases_the_pending_request() {
        let state = SelectionState::new();

        let _receiver = state.begin().unwrap();

        state.cancel().unwrap();

        let second = state.begin();

        assert!(second.is_ok())
    }
}
