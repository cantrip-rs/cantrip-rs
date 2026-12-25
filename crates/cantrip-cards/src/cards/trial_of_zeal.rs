use cantrip_api::*;
use cantrip_mechanics::effects::{damage_first_target, return_this_to_hand};
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::{CARTOUCHE_YOU_CONTROL_ENTERS, THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this enchantment enters, it deals 3 damage to any target." (CR 120.3): the target is chosen as the trigger goes on the
/// stack (CR 603.3d), and the enchantment is the source of the damage.
/// "When a Cartouche you control enters, return this enchantment to its owner's hand." (CR 603.6a, 400.7).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, damage_first_target::<3>, "When this enchantment enters, it deals 3 damage to any target.").targets(&[targets::ANY]),
        triggered(CARTOUCHE_YOU_CONTROL_ENTERS, return_this_to_hand, "When a Cartouche you control enters, return this enchantment to its owner's hand."),
    ],
    ..oracle::TRIAL_OF_ZEAL
};
