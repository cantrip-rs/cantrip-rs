use cantrip_api::*;
use cantrip_mechanics::crew::crew;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever this Vehicle attacks or blocks, return up to one target creature that crewed it this turn to its owner's hand"
/// (CR 115.1, 603.2, 702.122c): the creature is chosen as the ability goes on the stack, from those tapped to crew this Vehicle
/// this turn; none chosen means nothing returns. Haste (CR 702.10) and Crew 1 come from the card's keywords and the crew line.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ATTACKS_OR_BLOCKS,
            effects::return_first_target_to_hand,
            "Whenever this Vehicle attacks or blocks, return up to one target creature that crewed it this turn to its owner's hand.",
        )
        .targets(&[targets::CREATURE_THAT_CREWED_IT.optional()]),
        crew(1, "Crew 1"),
    ],
    ..oracle::GETAWAY_CAR
};
