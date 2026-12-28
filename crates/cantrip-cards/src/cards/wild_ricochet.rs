use cantrip_api::*;
use cantrip_mechanics::{copy, targets};
use cantrip_oracle as oracle;

/// "You may choose new targets for target instant or sorcery spell. Then copy that spell. You may choose new targets for the
/// copy" (CR 115.7d, 707.10c): the spell is retargeted first, and the copy is then made of it as it now stands, so its targets
/// are the ones it was given. Nothing is asked for a spell with no other legal target (CR 115.7d).
fn choose_new_targets_then_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = targets::object(g, item, 0) else { return Ok(()) };
    g.choose_new_targets(Target::Object(spell), item.controller)?;
    copy::copy_target_spell(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::INSTANT_OR_SORCERY_SPELL], choose_new_targets_then_copy),
    ..oracle::WILD_RICOCHET
};
