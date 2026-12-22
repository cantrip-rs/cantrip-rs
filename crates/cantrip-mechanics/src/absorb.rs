//! Absorb (CR 702.64), a static ability: "Absorb N" means "If a source would deal damage to this creature, prevent N of
//! that damage." It prevents N of each source's damage each time (CR 702.64b), and each instance applies separately (CR
//! 702.64c). Lymph Sliver gives it to Slivers.
//!
//! No ability an effect gives an object can prevent damage by itself (`AbilityDef`), so a card that grants absorb has
//! two parts: `ability(text)`, first in its `delayed`, is what the creatures are given and can lose, and
//! `granted::<N>(hint)`, in its `preventions`, prevents N of the damage dealt to a creature that has that ability. Two
//! such cards on the battlefield each prevent N. A creature that lost one of two instances and kept the other still has
//! N prevented by each card.

use cantrip_api::*;

/// "Absorb N" as the creature has it (CR 702.64a); `text` is the ability's full text. It applies in no layer: the damage is
/// prevented by `granted`, for as long as the creature has this.
pub const fn ability(text: &'static str) -> AbilityDef {
    AbilityDef::Static(StaticDef { text, layer: Layer::End, own: true, ..StaticDef::BLANK })
}

/// Damage to a creature that has the absorb this permanent's card gives: the first of its `delayed`, as
/// `statics::grant_delayed_ability` gives it.
fn to_a_creature_with_this_absorb(q: &dyn Query, asker: &Asker, d: &DamageEvent) -> bool {
    let (Target::Object(creature), Some(asks)) = (d.target, asker.instance()) else { return false };
    let absorb = AbilityRef::delayed(asks.ability.card, 0);
    q.chars(creature).abilities().any(|a| a == absorb)
}

fn n<const N: u32>(_: &dyn Query, _: &Asker, _: &DamageEvent) -> u32 {
    N
}

/// "Prevent N of that damage" (CR 702.64a-b, 615.10) for each creature the card has given `ability`; `hint` is shown to a
/// player who orders several such effects (CR 616.1).
pub const fn granted<const N: u32>(hint: &'static str) -> PreventionDef {
    PreventionDef { hint, applies: to_a_creature_with_this_absorb, amount: PreventionAmount::Specific(n::<N>), then: None }
}
