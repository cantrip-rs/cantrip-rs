use cantrip_api::*;
use cantrip_mechanics::{creature_cards_in_graveyard, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Undergrowth \u{2014} When this creature enters, you gain 1 life for each creature card in your graveyard" (CR 207.2c, 119.3): counted as
/// the ability resolves, in your graveyard alone.
fn gain_one_for_each_creature_card_in_your_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let count = creature_cards_in_graveyard(g, item.controller) as i32;
    g.gain_life(item.controller, count);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        gain_one_for_each_creature_card_in_your_graveyard,
        "Undergrowth \u{2014} When this creature enters, you gain 1 life for each creature card in your graveyard.",
    )],
    ..oracle::KRAUL_FORAGERS
};
