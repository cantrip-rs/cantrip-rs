use cantrip_api::*;
use cantrip_mechanics::madness;
use cantrip_oracle as oracle;

/// "Return to your hand all cards in your graveyard that you cycled or discarded this turn." (CR 701.9a, 702.29a). Cycling a card discards
/// it, so the discard history covers both, and a card with madness that was not cast counts (the ruling, `madness::discarded_this_turn`).
/// A card that left the graveyard and came back is a new object that was not discarded (CR 400.7).
fn return_cycled_or_discarded_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let back: Vec<ObjectId> = g.state().graveyard_cards(you).filter(|&card| madness::discarded_this_turn(g, card)).collect();
    g.return_to_hand(&back);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], return_cycled_or_discarded_this_turn), ..oracle::SHADOW_OF_THE_GRAVE };
