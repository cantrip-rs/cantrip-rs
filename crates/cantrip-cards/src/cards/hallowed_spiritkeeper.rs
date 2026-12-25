use cantrip_api::*;
use cantrip_mechanics::{creature_cards_in_graveyard, tokens, triggers::THIS_DIES};
use cantrip_oracle as oracle;

/// "When this creature dies, create X 1/1 white Spirit creature tokens with flying, where X is the number of creature cards in
/// your graveyard." X is counted as the ability resolves (CR 608.2h), so Hallowed Spiritkeeper itself, now in the graveyard,
/// counts. X of 0 makes no tokens.
fn create_spirits(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = creature_cards_in_graveyard(g, item.controller) as u32;
    tokens::create(g, item.controller, &tokens::WHITE_FLYING_SPIRIT, x)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_DIES,
        create_spirits,
        "When this creature dies, create X 1/1 white Spirit creature tokens with flying, where X is the number of creature cards in your graveyard.",
    )],
    ..oracle::HALLOWED_SPIRITKEEPER
};

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_FLYING_SPIRIT];
