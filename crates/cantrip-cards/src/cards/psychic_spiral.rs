use cantrip_api::*;
use cantrip_mechanics::{library, targets};
use cantrip_oracle as oracle;

/// "Shuffle all cards from your graveyard into your library. Target player mills that many cards." The cards are counted,
/// then shuffled into the library (CR 701.24c), and the target player mills that many (CR 701.17a).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let count = count_u32(g.state().graveyard_cards(item.controller).count());
    library::shuffle_graveyard_into_library(g, item.controller);
    if let Some(player) = targets::player(g, item, 0) {
        g.mill(player, count);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PLAYER], effect), ..oracle::PSYCHIC_SPIRAL };
