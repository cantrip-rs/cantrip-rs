use cantrip_api::*;
use cantrip_mechanics::effects::return_this_to_hand;
use cantrip_mechanics::triggers::{CARTOUCHE_YOU_CONTROL_ENTERS, THIS_ENTERS};
use cantrip_mechanics::{target_player_sacrifices_a_creature, targets};
use cantrip_oracle as oracle;

/// "When this enchantment enters, target opponent sacrifices a creature of their choice." (CR 701.21a): the targeted opponent
/// chooses and sacrifices one creature they control, taken without a question when they control only one.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, target_player_sacrifices_a_creature, "When this enchantment enters, target opponent sacrifices a creature of their choice.")
            .targets(&[targets::OPPONENT]),
        triggered(CARTOUCHE_YOU_CONTROL_ENTERS, return_this_to_hand, "When a Cartouche you control enters, return this enchantment to its owner's hand."),
    ],
    ..oracle::TRIAL_OF_AMBITION
};
