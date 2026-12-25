use cantrip_api::*;
use cantrip_mechanics::{copy, targets};
use cantrip_oracle as oracle;

/// "Target instant or sorcery spell that targets only a single permanent or player" (CR 115.1, 115.9): judged as Radiate is cast and
/// again as it resolves (CR 608.2b).
fn instant_or_sorcery_spell_aimed_at_one(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::INSTANT_OR_SORCERY_SPELL.filter)(q, asker, t) && targets::targets_only_a_single_permanent_or_player(q, asker, t)
}

/// "Copy that spell for each other permanent or player the spell could target. Each copy targets a different one."
fn copy_for_each_other(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = targets::object(g, item, 0) else { return Ok(()) };
    copy::copy_for_each_other_it_could_target(g, item, Target::Object(spell), |_, _| true)
}

pub static CARD: CardDef = CardDef { spell: spell(&[target(instant_or_sorcery_spell_aimed_at_one)], copy_for_each_other), ..oracle::RADIATE };
