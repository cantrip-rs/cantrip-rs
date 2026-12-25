use cantrip_api::*;
use cantrip_mechanics::{effects, library, triggers};
use cantrip_oracle as oracle;

/// "When this creature dies, exile it, then shuffle all creature cards from your graveyard into your library." The exile finds
/// the card only if it is still in the graveyard (CR 400.7e), and the shuffle still happens when it is not, or when no
/// creature card is there to move (CR 701.24d). "Your graveyard" is the ability's controller's, whoever owns Barishi (CR 109.5).
fn exile_it_then_shuffle_creature_cards_into_library(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::exile_what_it_became(g, item.object);
    library::shuffle_creature_cards_from_graveyard_into_library(g, item.controller);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        exile_it_then_shuffle_creature_cards_into_library,
        "When this creature dies, exile it, then shuffle all creature cards from your graveyard into your library.",
    )],
    ..oracle::BARISHI
};
