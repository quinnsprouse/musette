use super::{Ask, Service, State, Status};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

// why: a stand-in for macOS's login items, so a scene's switch turns and nothing is asked of the system. It answers what the scene gave it until the switch is turned, and after that what the switch last asked for.
struct Preview {
    held: Status,
    turned: AtomicBool,
    open: AtomicBool,
}

impl Service for Preview {
    fn status(&self) -> Status {
        match (
            self.turned.load(Ordering::Relaxed),
            self.open.load(Ordering::Relaxed),
        ) {
            (false, _) => self.held,
            (true, true) => Status::On,
            (true, false) => Status::Off,
        }
    }
    fn set(&self, open: bool) {
        self.open.store(open, Ordering::Relaxed);
        self.turned.store(true, Ordering::Relaxed);
    }
}

impl State {
    // why: for a scene: the answer macOS gave to `asked`, landed the way the real one's is.
    pub fn preview(&mut self, asked: Ask, status: Status) {
        self.service(Arc::new(Preview {
            held: status,
            turned: AtomicBool::new(false),
            open: AtomicBool::new(false),
        }));
        self.land(asked, status);
    }
}
