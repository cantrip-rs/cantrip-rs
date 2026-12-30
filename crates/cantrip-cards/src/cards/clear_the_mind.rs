use cantrip_api::*;
use cantrip_mechanics::{effects, library, targets};
use cantrip_oracle as oracle;

/// "Target player shuffles their graveyard into their library. Draw a card." (CR 701.24a, 121.1): the target player's graveyard
/// goes into their library and that library is shuffled; then the controller draws one card. With the target gone the spell
/// does not resolve (CR 608.2b), so nothing is drawn either.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    library::shuffle_graveyard_into_library(g, player);
    g.end_sentence();
    effects::draw_a_card(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PLAYER], effect), ..oracle::CLEAR_THE_MIND };
