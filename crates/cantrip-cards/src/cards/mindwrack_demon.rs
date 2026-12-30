use cantrip_api::*;
use cantrip_mechanics::{delirium, effects, triggers::{THIS_ENTERS, YOUR_UPKEEP}};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, you lose 4 life unless there are four or more card types among cards in your graveyard."
fn lose_four_unless_delirium(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if delirium(g, item.controller) {
        return Ok(());
    }
    effects::you_lose_life::<4>(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::you_mill::<4>, "When this creature enters, mill four cards."),
        triggered(
            YOUR_UPKEEP,
            lose_four_unless_delirium,
            "Delirium \u{2014} At the beginning of your upkeep, you lose 4 life unless there are four or more card types among cards in your graveyard.",
        ),
    ],
    ..oracle::MINDWRACK_DEMON
};
