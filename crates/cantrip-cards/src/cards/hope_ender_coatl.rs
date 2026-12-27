use cantrip_api::*;
use cantrip_mechanics::{devoid, effects, targets, triggers::CAST_THIS_SPELL};
use cantrip_oracle as oracle;

/// "Target spell an opponent controls" (CR 115.1, 112.1): any spell on the stack another player controls.
fn spell_an_opponent_controls(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::SPELL.filter)(q, asker, t) && matches!(t, Target::Object(id) if q.controller(id) != asker.controller)
}

/// "Counter target spell an opponent controls unless they pay {1}" (CR 118.12a, 701.6a), as this spell is cast (CR 603.2): the trigger
/// resolves before the spell and even if the spell is countered.
pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[triggered(
        CAST_THIS_SPELL,
        effects::counter_first_target_unless_pays::<1>,
        "When you cast this spell, counter target spell an opponent controls unless they pay {1}.",
    )
    .targets(&[target(spell_an_opponent_controls)])],
    ..oracle::HOPE_ENDER_COATL
};
