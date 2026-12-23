use cantrip_api::*;
use cantrip_mechanics::{clash, effects, triggers::THIS_DIES};
use cantrip_oracle as oracle;

/// "When this creature dies, clash with an opponent. If you win, return this card to its owner's hand" (CR 603.10a, 701.30): the
/// card as it became in the graveyard goes back to the hand, and it clashes even if it has since left the graveyard.
fn clash_and_return(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if clash::with_an_opponent(g, item)?.won {
        effects::return_what_it_became_to_hand(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_DIES,
        clash_and_return,
        "When this creature dies, clash with an opponent. If you win, return this card to its owner's hand.",
    )],
    ..oracle::RINGSKIPPER
};
