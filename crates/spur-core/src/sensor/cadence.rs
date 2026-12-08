use super::CrankData;

// why: no rider turns the cranks faster than this, so a higher figure is a counter glitch or a reconnect, not a cadence.
pub const MAX_RPM: u16 = 250;

const TICKS_PER_MINUTE: u32 = 60 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CadenceUpdate {
    First,
    Rpm(u16),
    // why: the caller times how long it has gone without a new revolution and decides when cadence is stale.
    NoNewRevolution,
    Rejected,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CadenceMeter {
    last: Option<CrankData>,
}

impl CadenceMeter {
    pub fn new() -> CadenceMeter {
        CadenceMeter::default()
    }

    pub fn reset(&mut self) {
        self.last = None;
    }

    pub fn update(&mut self, crank: CrankData) -> CadenceUpdate {
        let Some(last) = self.last else {
            self.last = Some(crank);
            return CadenceUpdate::First;
        };
        let revolutions = crank.revolutions.wrapping_sub(last.revolutions);
        if revolutions == 0 {
            return CadenceUpdate::NoNewRevolution;
        }
        self.last = Some(crank);
        let ticks = crank.event_time.wrapping_sub(last.event_time);
        match rpm(revolutions, ticks) {
            Some(rpm) if rpm <= MAX_RPM => CadenceUpdate::Rpm(rpm),
            Some(_) | None => CadenceUpdate::Rejected,
        }
    }
}

fn rpm(revolutions: u16, ticks: u16) -> Option<u16> {
    let ticks = u32::from(ticks);
    let scaled = u32::from(revolutions).checked_mul(TICKS_PER_MINUTE)?;
    let rounded = scaled.checked_add(ticks / 2)?.checked_div(ticks)?;
    u16::try_from(rounded).ok()
}
