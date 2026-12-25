use cantrip_api::*;
use cantrip_mechanics::{gravestorm, library, targets};
use cantrip_oracle as oracle;

/// "Search target player's library for a card and exile it. Then that player shuffles." (CR 701.23a, 701.23d): any card.
fn exile_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::exile_cards_from_target_players_library(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], exile_a_card),
    abilities: &[gravestorm::trigger(
        "Gravestorm (When you cast this spell, copy it for each permanent put into a graveyard this turn. You may choose new targets for the copies.)",
    )],
    ..oracle::BITTER_ORDEAL
};
