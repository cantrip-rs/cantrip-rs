//! Frenzy (CR 702.68), a triggered ability: "Frenzy N" means "Whenever this creature attacks and isn't blocked, it gets
//! +N/+0 until end of turn." Each instance triggers separately (CR 702.68b). Frenzy Sliver gives it to Slivers.
//!
//! A card with frenzy lists `trigger::<N>(text)` among its `abilities`, or in its `delayed` to grant it.

use cantrip_api::*;

/// "It gets +N/+0 until end of turn" (CR 611.2a, 613.4c): the unblocked attacker, the trigger's subject.
fn attacker_gets<const N: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(attacker) = item.subject {
        crate::pump(g, item.object, attacker, N, 0);
    }
    Ok(())
}

/// "Frenzy N" (CR 702.68a); `text` is the ability's full text.
pub const fn trigger<const N: i32>(text: &'static str) -> AbilityDef {
    triggered(when_asked(EventMask::UNBLOCKED, crate::triggers::this_attacks_and_isnt_blocked), attacker_gets::<N>, text)
}
