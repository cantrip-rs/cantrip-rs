use cantrip_api::*;
use cantrip_mechanics::{effects, library, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "ExileRootingKavu",
    "exile Rooting Kavu to shuffle the creature cards from your graveyard into your library?",
    "The creature cards from your graveyard are shuffled into your library",
    "Exile it",
    "Don't",
);

/// "When this creature dies, you may exile it. If you do, shuffle all creature cards from your graveyard into your library." (CR
/// 603.10a, 118.12, 400.7): the player is asked only while the Kavu is still in the graveyard (`effects::may_exile_it`, CR 608.2d),
/// and only if they choose to exile it does the shuffle happen. Exiled, the Kavu is not among the creature cards shuffled in.
fn exile_it_then_shuffle_creature_cards_into_library(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::may_exile_it(g, item, &ASK)? {
        library::shuffle_creature_cards_from_graveyard_into_library(g, item.controller);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        exile_it_then_shuffle_creature_cards_into_library,
        "When this creature dies, you may exile it. If you do, shuffle all creature cards from your graveyard into your library.",
    )],
    ..oracle::ROOTING_KAVU
};
