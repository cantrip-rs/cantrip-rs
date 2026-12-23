use cantrip_api::*;
use cantrip_mechanics::{effects, replicate};
use cantrip_oracle as oracle;

/// "Target triggered ability or colorless spell" (CR 115.1): a triggered ability on the stack, or a spell there with no
/// color. An activated ability is not one.
fn target_trigger_or_colorless_spell(q: &dyn Query, _: &Asker, target: Target) -> bool {
    match target {
        Target::Ability(serial) => q.state().stack.iter().any(|i| i.serial == serial && i.kind == StackKind::Triggered),
        Target::Object(id) => q.state().stack.iter().any(|i| i.kind == StackKind::Spell && i.object == id)
            && q.chars(id).colors.is_empty(),
        _ => false,
    }
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(target_trigger_or_colorless_spell)], effects::counter_first_target_spell_or_ability),
    kicker: multikicker(mana("{1}")),
    abilities: &[replicate::trigger("Replicate {1} (When you cast this spell, copy it for each time you paid its replicate cost. You may choose new targets for the copies.)")],
    ..oracle::CONSIGN_TO_MEMORY
};
