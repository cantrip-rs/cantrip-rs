use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Target opponent puts a card from their hand on top of their library." That player chooses it (CR 608.2d).
fn put_one_back(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    effects::put_cards_from_hand_on_top(g, player, item.object, 1)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, put_one_back, "When this creature enters, target opponent puts a card from their hand on top of their library.")
        .targets(&[targets::OPPONENT])],
    ..oracle::CHITTERING_RATS
};
