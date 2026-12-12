use {
    crate::{
        application::ports::selection::SelectionPort,
        domain::{
            capture::target::CaptureTarget, selection::error::SelectionError,
        },
    },
    futures::{
        FutureExt,
        channel::oneshot,
        future::{BoxFuture, Either, Shared, select},
    },
    std::sync::{Arc, Mutex},
    tauri::{Emitter, Manager},
};

struct SelectionReadiness {
    ready: bool,
    sender: Option<oneshot::Sender<()>>,
    receiver: Shared<BoxFuture<'static, ()>>,
}

pub(crate) struct SelectionState {
    pending:
        Mutex<Option<oneshot::Sender<Result<CaptureTarget, SelectionError>>>>,
    readiness: Mutex<SelectionReadiness>,
}

impl SelectionState {
    pub(crate) fn new() -> Self {
        let (sender, receiver) = oneshot::channel();

        // A readiness future é compartilhada e pode ser aguardada
        // novamente, mesmo que uma espera anterior tenha sido cancelada.
        let receiver = async move {
            let _ = receiver.await;
        }
        .boxed()
        .shared();

        Self {
            pending: Mutex::new(None),
            readiness: Mutex::new(SelectionReadiness {
                ready: false,
                sender: Some(sender),
                receiver,
            }),
        }
    }

    pub(crate) fn mark_ready(&self) -> Result<(), SelectionError> {
        println!("[Selection] mark_ready() called");

        let mut readiness =
            self.readiness.lock().map_err(|_| SelectionError::RequestFailed)?;

        if readiness.ready {
            return Ok(());
        }

        readiness.ready = true;

        if let Some(sender) = readiness.sender.take() {
            let _ = sender.send(());
        }

        Ok(())
    }

    pub(crate) async fn wait_until_ready(&self) -> Result<(), SelectionError> {
        let receiver = {
            let readiness = self
                .readiness
                .lock()
                .map_err(|_| SelectionError::RequestFailed)?;

            if readiness.ready {
                return Ok(());
            }

            readiness.receiver.clone()
        };

        receiver.await;

        Ok(())
    }

    pub(crate) fn begin(
        &self,
    ) -> Result<
        oneshot::Receiver<Result<CaptureTarget, SelectionError>>,
        SelectionError,
    > {
        let (sender, receiver) = oneshot::channel();

        let mut pending =
            self.pending.lock().map_err(|_| SelectionError::RequestFailed)?;

        if pending.is_some() {
            return Err(SelectionError::SelectionAlreadyActive);
        }

        *pending = Some(sender);

        Ok(receiver)
    }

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
        let window = self
            .app_handle
            .get_webview_window("selection")
            .ok_or(SelectionError::RequestFailed)?;

        let receiver = self.state.begin()?;

        println!("[Selection] Window found: {}", window.label());

        if window.show().is_err() {
            let _ = self.state.cancel();
            return Err(SelectionError::RequestFailed);
        }

        if window.set_focus().is_err() {
            let _ = window.hide();
            let _ = self.state.cancel();
            return Err(SelectionError::RequestFailed);
        }

        println!("[Selection] Waiting for frontend readiness...");

        // Aguarda simultaneamente:
        // 1. O frontend sinalizar que está pronto.
        // 2. O usuário concluir ou cancelar a seleção.
        let readiness_future = self.state.wait_until_ready().boxed();
        let selection_future = receiver.boxed();

        let result = match select(readiness_future, selection_future).await {
            // O frontend ficou pronto primeiro.
            Either::Left((readiness_result, selection_future)) => {
                match readiness_result {
                    Ok(()) => {
                        println!("[Selection] Frontend is ready!");

                        println!("[Selection] Emitting selection-request...");

                        match self.app_handle.emit_to(
                            "selection",
                            "selection-request",
                            (),
                        ) {
                            Ok(()) => {
                                println!(
                                    "[Selection] Event emitted successfully!"
                                );

                                selection_future.await.unwrap_or(Err(
                                    SelectionError::RequestFailed,
                                ))
                            }
                            Err(error) => {
                                eprintln!(
                                    "[Selection] Event emission failed: {error}"
                                );

                                let _ = self.state.cancel();

                                Err(SelectionError::RequestFailed)
                            }
                        }
                    }
                    Err(error) => {
                        let _ = self.state.cancel();
                        Err(error)
                    }
                }
            }

            // O usuário concluiu ou cancelou antes de o frontend
            // sinalizar que está pronto.
            Either::Right((selection_result, _readiness_future)) => {
                println!(
                    "[Selection] Selection resolved before frontend readiness."
                );

                selection_result.unwrap_or(Err(SelectionError::RequestFailed))
            }
        };

        // A janela é escondida independentemente de conclusão ou
        // cancelamento, inclusive quando o usuário cancela durante
        // a espera de prontidão.
        let _ = window.hide();

        result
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

        assert!(state.complete(target).is_ok());

        let received = futures::executor::block_on(receiver).unwrap();

        assert!(matches!(received, Ok(CaptureTarget::Screen(1))));
    }

    #[test]
    fn complete_releases_the_pending_request() {
        let state = SelectionState::new();

        let _receiver = state.begin().unwrap();

        state.complete(CaptureTarget::Screen(1)).unwrap();

        assert!(state.begin().is_ok());
    }

    #[test]
    fn cancel_sends_the_cancellation_error() {
        let state = SelectionState::new();

        let receiver = state.begin().unwrap();

        state.cancel().unwrap();

        let received = futures::executor::block_on(receiver).unwrap();

        assert!(matches!(received, Err(SelectionError::Cancelled)));
    }

    #[test]
    fn cancel_releases_the_pending_request() {
        let state = SelectionState::new();

        let _receiver = state.begin().unwrap();

        state.cancel().unwrap();

        assert!(state.begin().is_ok());
    }

    #[test]
    fn readiness_is_preserved_before_waiting() {
        let state = SelectionState::new();

        state.mark_ready().unwrap();

        let result = futures::executor::block_on(state.wait_until_ready());

        assert!(result.is_ok());
    }

    #[test]
    fn readiness_can_be_waited_on_multiple_times() {
        let state = SelectionState::new();

        state.mark_ready().unwrap();

        assert!(futures::executor::block_on(state.wait_until_ready()).is_ok());

        assert!(futures::executor::block_on(state.wait_until_ready()).is_ok());
    }

    #[test]
    fn readiness_can_only_be_marked_once_without_error() {
        let state = SelectionState::new();

        assert!(state.mark_ready().is_ok());
        assert!(state.mark_ready().is_ok());
    }
}
