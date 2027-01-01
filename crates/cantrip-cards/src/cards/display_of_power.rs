use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Copy any number of target instant and/or sorcery spells. You may choose new targets for the copies." (CR 115.1, 707.10, 707.10c):
/// one copy of each target still legal (CR 608.2b), put onto the stack in the order its controller likes (the ruling).
fn copy_each_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let spells = targets::legal_objects(g, item);
    g.copy_spells_times(&spells, item.controller, true, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::CantBeCopied]),
    spell: spell(&[targets::INSTANT_OR_SORCERY_SPELL.between(0, TargetSpec::ANY_NUMBER)], copy_each_target),
    ..oracle::DISPLAY_OF_POWER
};
