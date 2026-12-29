use cantrip_api::*;
use cantrip_mechanics::{effects, library, targets};
use cantrip_oracle as oracle;

/// "Target player shuffles their graveyard into their library" (CR 701.24a), then "Draw a card." (CR 121.1). Nothing happens, and
/// nothing is drawn, when the target player is no longer legal (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = targets::player(g, item, 0) {
        library::shuffle_graveyard_into_library(g, player);
        g.end_sentence();
        effects::draw(g, item, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PLAYER], effect), ..oracle::LEARN_FROM_THE_PAST };
