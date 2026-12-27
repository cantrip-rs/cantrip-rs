use cantrip_api::*;
use cantrip_mechanics::{cast_from_your_hand, cleave, effects, targets};
use cantrip_oracle as oracle;

/// "Target spell that wasn't cast from its owner's hand" (CR 601.2a): one cast from another zone or from another player's hand. A
/// copy made on the stack was not cast at all (CR 707.10), so it is one too.
fn spell_not_cast_from_its_owners_hand(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::SPELL.filter)(q, asker, t) && matches!(t, Target::Object(spell) if !cast_from_your_hand(q, spell, q.obj(spell).owner))
}

/// Cast for its cleave cost, the spell may target any spell (CR 702.148a).
pub static CARD: CardDef = CardDef {
    spell: spell(&[target(spell_not_cast_from_its_owners_hand)], effects::counter_first_target),
    ways: &[cleave::way(mana("{1}{U}{U}"), "Cleave {1}{U}{U}").targets(&[targets::SPELL])],
    ..oracle::WASH_AWAY
};
