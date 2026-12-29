use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Spell that targets a permanent you control" (CR 115.1a, 115.9b): at least one of its targets is, now, a permanent you control,
/// a legal target for that spell or not.
fn spell_that_targets_a_permanent_you_control(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::spell_with_a_target(q, t, |target| targets::permanent_you_control_filter(q, asker, target))
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(spell_that_targets_a_permanent_you_control)], effects::counter_first_target),
    ..oracle::REBUFF_THE_WICKED
};
