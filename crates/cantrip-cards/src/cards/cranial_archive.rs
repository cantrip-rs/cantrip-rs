use cantrip_api::*;
use cantrip_mechanics::{effects, library, targets};
use cantrip_oracle as oracle;

/// "Target player shuffles their graveyard into their library. Draw a card." (CR 701.24a, 121.1): the draw is the controller's.
fn shuffle_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = targets::player(g, item, 0) {
        library::shuffle_graveyard_into_library(g, player);
    }
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}").and(EXILE_THIS), shuffle_and_draw, "{2}, Exile this artifact: Target player shuffles their graveyard into their library. Draw a card.")
        .targets(&[targets::PLAYER])],
    ..oracle::CRANIAL_ARCHIVE
};
