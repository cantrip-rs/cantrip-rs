//! The night designation (CR 732.1) as a condition printed cards read.

use cantrip_api::*;

/// "If it's night" (CR 732.1): true while the game has the night designation, and false when it has the day designation or
/// neither. It is read when the spell or ability asks it, so a "+2/+0 if it's night" on a spell is checked as the spell
/// resolves (CR 608.2c). Wolf Strike, Olivia's Midnight Ambush and Moonrager's Slash print it; Moonrager's Slash reads it as its
/// cost is determined (CR 601.2f).
pub fn it_is_night(q: &dyn Query) -> bool {
    q.state().turn.day_night == DayNight::Night
}
