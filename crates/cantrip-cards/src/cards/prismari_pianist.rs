use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers::INSTANT_OR_SORCERY_YOU_CAST};
use cantrip_oracle as oracle;

/// "Create a 1/1 blue and red Elemental creature token. If that spell's mana value is 5 or greater, create three of those tokens
/// instead" (CR 111.1): the mana value is read as the trigger resolves, from the spell it is about; if that spell has left
/// the stack, as it last was there (CR 608.2h).
fn create_elementals(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(spell) = item.subject else { return Ok(()) };
    let count = if g.mana_value(spell) >= 5 { 3 } else { 1 };
    tokens::create(g, item.controller, &tokens::ELEMENTAL_1_1_BLUE_RED, count)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        INSTANT_OR_SORCERY_YOU_CAST,
        create_elementals,
        "Whenever you cast an instant or sorcery spell, create a 1/1 blue and red Elemental creature token. If that spell's mana value is 5 or greater, create three of those tokens instead.",
    )],
    ..oracle::PRISMARI_PIANIST
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELEMENTAL_1_1_BLUE_RED];
