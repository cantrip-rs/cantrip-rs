use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Target creature card of an opponent's choice from your graveyard" (CR 603.3d, 601.7a): an opponent chooses which creature card it
/// is as the ability goes on the stack, the one its controller picks when there are several. It is still the controller's ability,
/// so "your graveyard" is the controller's.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::return_first_target_to_hand,
        "When this creature enters, return target creature card of an opponent's choice from your graveyard to your hand.",
    )
    .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD.of_an_opponents_choice()])],
    ..oracle::MAUSOLEUM_TURNKEY
};
