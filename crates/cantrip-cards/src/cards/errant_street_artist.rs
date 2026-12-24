use cantrip_api::*;
use cantrip_mechanics::{copy, targets};
use cantrip_oracle as oracle;

/// "Target spell you control that wasn't cast" (CR 115.1, 707.10): a spell on the stack under the ability's controller's control
/// that this turn's history has no cast of (a spell leaves the stack in the turn it was cast). A copy put onto the stack wasn't
/// cast; a copy of a card that was cast (Isochron Scepter, CR 707.12) was.
fn spell_you_control_that_was_not_cast(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::SPELL.filter)(q, asker, t)
        && matches!(t, Target::Object(id) if q.controller(id) == asker.controller && q.history().cast_of(id).is_none())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{U}").and(TAP),
        copy::copy_target_spell,
        "{1}{U}, {T}: Copy target spell you control that wasn't cast. You may choose new targets for the copy.",
    )
    .targets(&[target(spell_you_control_that_was_not_cast)])],
    ..oracle::ERRANT_STREET_ARTIST
};
