use cantrip_api::*;
use cantrip_mechanics::{creature_cards_in_graveyard, tokens, triggers::THIS_DIES};
use cantrip_oracle as oracle;

/// "When this creature dies, create an X/X green Elemental creature token, where X is the number of creature cards in your
/// graveyard." X is counted as the ability resolves (CR 608.2h), so Seed Guardian itself, now in the graveyard, counts.
fn create_elemental(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = creature_cards_in_graveyard(g, item.controller) as i32;
    tokens::create_sized(g, item.object, item.controller, &tokens::ELEMENTAL_X_X_GREEN, (x, x), 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_DIES,
        create_elemental,
        "When this creature dies, create an X/X green Elemental creature token, where X is the number of creature cards in your graveyard.",
    )],
    ..oracle::SEED_GUARDIAN
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELEMENTAL_X_X_GREEN];
