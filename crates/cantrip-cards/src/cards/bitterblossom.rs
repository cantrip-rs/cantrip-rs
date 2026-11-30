use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers::YOUR_UPKEEP};
use cantrip_oracle as oracle;

/// "You lose 1 life and create a 1/1 black Faerie Rogue creature token with flying" (CR 119.3, 701.7a): the life is lost
/// first, and the token comes whether or not any life was lost (losing life is not a cost, and the ruling gives the token
/// even at 0 life).
fn lose_life_and_create_a_faerie_rogue(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.lose_life(item.controller, 1);
    tokens::create(g, item.controller, &tokens::FAERIE_ROGUE, 1)?;
    Ok(())
}

/// Kindred Enchantment - Faerie: its card types and subtype are read from its characteristics.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOUR_UPKEEP,
        lose_life_and_create_a_faerie_rogue,
        "At the beginning of your upkeep, you lose 1 life and create a 1/1 black Faerie Rogue creature token with flying.",
    )],
    ..oracle::BITTERBLOSSOM
};

pub static EXTRA: &[&CardDef] = &[&tokens::FAERIE_ROGUE];
