use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, you gain 1 life for each card in your graveyard." (CR 119.3, 108.2b): the cards are read with
/// `graveyard_cards`, so a token that just died is not counted.
fn gain_1_life_for_each_card_in_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = g.state().graveyard_cards(item.controller).count() as i32;
    effects::gain_life(g, item, cards)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        gain_1_life_for_each_card_in_graveyard,
        "When this creature enters, you gain 1 life for each card in your graveyard.",
    )],
    ..oracle::ANCESTORS_CHOSEN
};
