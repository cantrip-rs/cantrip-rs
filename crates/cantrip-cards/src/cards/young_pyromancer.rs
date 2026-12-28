use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers::INSTANT_OR_SORCERY_YOU_CAST};
use cantrip_oracle as oracle;

/// "Create a 1/1 red Elemental creature token." (CR 111.1) under the ability's controller as it resolves.
fn create_an_elemental(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::ELEMENTAL_1_1_RED, 1)?;
    Ok(())
}

/// "Whenever you cast an instant or sorcery spell, ..." (CR 603.2, 601.2i): a copy is not cast (CR 707.10); the ability goes on
/// the stack above the spell and resolves whether or not the spell is countered.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        INSTANT_OR_SORCERY_YOU_CAST,
        create_an_elemental,
        "Whenever you cast an instant or sorcery spell, create a 1/1 red Elemental creature token.",
    )],
    ..oracle::YOUNG_PYROMANCER
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELEMENTAL_1_1_RED];
