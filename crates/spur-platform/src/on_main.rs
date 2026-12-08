use crate::OffMainThread;
use dispatch2::MainThreadBound;
use objc2::MainThreadMarker;

// why: the menu-bar item and the Bluetooth manager live on the main thread, but Rune's update closures must be Send; this carries one inside them and opens it only on the main thread, where those closures run.
pub struct OnMain<T>(MainThreadBound<T>);

impl<T> OnMain<T> {
    pub fn new(value: T) -> Result<Self, OffMainThread> {
        let mtm = MainThreadMarker::new().ok_or(OffMainThread)?;
        Ok(Self(MainThreadBound::new(value, mtm)))
    }

    pub fn get(&self) -> Result<&T, OffMainThread> {
        let mtm = MainThreadMarker::new().ok_or(OffMainThread)?;
        Ok(self.0.get(mtm))
    }
}
