use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Spell that targets a creature" (CR 115.1a, 115.9b): at least one of its targets is, now, a creature on the battlefield.
fn spell_that_targets_a_creature(q: &dyn Query, _: &Asker, t: Target) -> bool {
    targets::spell_with_a_target(q, t, |target| targets::is_a_creature(q, target))
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(spell_that_targets_a_creature)], effects::counter_first_target),
    ..oracle::INTERVENE
};
