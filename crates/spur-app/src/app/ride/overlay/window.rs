use super::Overlay;
use crate::app::ride::window::{Observation, Request, RequestWindow, WindowState};
use rune::Tx;

impl Overlay {
    pub fn attach_window(&mut self, request: RequestWindow, enabled: bool, tx: &mut Tx) -> bool {
        self.window.ask = Some(request);
        self.enable_window(enabled, tx)
    }

    pub fn enable_window(&mut self, enabled: bool, tx: &mut Tx) -> bool {
        if self.window.ask.is_none() {
            return false;
        }
        self.window.reset();
        self.window.state = if enabled {
            WindowState::On
        } else {
            WindowState::Off
        };
        self.refresh(self.now(), tx)
    }

    pub fn receive_window(&mut self, request: &Request, result: Observation, tx: &mut Tx) -> bool {
        let now = self.now();
        self.window.accept(request, result, now) && self.refresh(now, tx)
    }

    pub fn window_state(&self) -> WindowState {
        self.window.state
    }
}
