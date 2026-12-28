//! Bloodthirst (CR 702.54), a static ability: "Bloodthirst N" means "If an opponent was dealt damage this turn, this permanent enters
//! with N +1/+1 counters on it" (CR 702.54a), and "Bloodthirst X" "This permanent enters with X +1/+1 counters on it, where X is
//! the total damage your opponents have been dealt this turn" (CR 702.54b). The permanent has it as any ability: a card prints it
//! among its `abilities`, or lists it in `delayed` to give it (Bloodlord of Vaasgoth). Each instance applies separately
//! (CR 702.54c), as the core has it (`AbilityDef::EntersWith`), however the permanent comes to enter.

use crate::history::damage_dealt_to_opponents_this_turn;
use cantrip_api::*;

/// "Bloodthirst N" (CR 702.54a).
pub const fn bloodthirst<const N: u32>() -> AbilityDef {
    let text = match N {
        1 => "Bloodthirst 1",
        2 => "Bloodthirst 2",
        3 => "Bloodthirst 3",
        6 => "Bloodthirst 6",
        _ => panic!("no card prints this bloodthirst: add its text"),
    };
    AbilityDef::EntersWith(EntersWithDef { counter: |_, _| CounterKind::PlusOne, count: fixed::<N>, text })
}

/// "Bloodthirst X" (CR 702.54b).
pub const BLOODTHIRST_X: AbilityDef = AbilityDef::EntersWith(EntersWithDef { counter: |_, _| CounterKind::PlusOne, count: dealt, text: "Bloodthirst X" });

fn fixed<const N: u32>(q: &dyn Query, entering: &Entering) -> u32 {
    if dealt(q, entering) > 0 { N } else { 0 }
}

/// The total damage the opponents of the player it enters under have been dealt this turn.
fn dealt(q: &dyn Query, entering: &Entering) -> u32 {
    damage_dealt_to_opponents_this_turn(q.history(), q.state(), entering.controller)
}
