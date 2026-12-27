use cantrip_api::*;
use cantrip_mechanics::{library, targets, triggers};
use cantrip_oracle as oracle;

/// "Shuffle all creature cards from target player's graveyard into that player's library." (CR 701.24d): the shuffle happens
/// even when no creature card is there. The shuffle is the target player's, whoever cast the spell. If the target is gone
/// as this resolves, nothing happens (CR 608.2b). Cycling is CR 702.29a.
fn shuffle_creature_cards_into_library(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = targets::player(g, item, 0) {
        library::shuffle_creature_cards_from_graveyard_into_library(g, player);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], shuffle_creature_cards_into_library),
    abilities: &[triggers::cycling(mana("{2}"), "Cycling {2} ({2}, Discard this card: Draw a card.)")],
    ..oracle::REPOPULATE
};
