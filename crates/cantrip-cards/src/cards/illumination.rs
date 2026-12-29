use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target artifact or enchantment spell" (CR 115.1a, 112.1): an artifact creature spell is one too.
fn artifact_or_enchantment_spell(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::SPELL.filter)(q, asker, t)
        && matches!(t, Target::Object(id) if q.chars(id).is(CardType::Artifact) || q.chars(id).is(CardType::Enchantment))
}

/// "Counter target artifact or enchantment spell. Its controller gains life equal to its mana value." (CR 701.6a, 119.3, 202.3): its
/// controller and its mana value are the ones it had on the stack (CR 608.2h), and the life is gained also when the spell can't be
/// countered; with its one target gone the spell doesn't resolve (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = targets::object(g, item, 0) else { return Ok(()) };
    let its_controller = g.controller(spell);
    let mana_value = g.mana_value(spell) as i32;
    effects::counter_first_target(g, item)?;
    g.end_sentence();
    g.gain_life(its_controller, mana_value);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[target(artifact_or_enchantment_spell)], effect), ..oracle::ILLUMINATION };
