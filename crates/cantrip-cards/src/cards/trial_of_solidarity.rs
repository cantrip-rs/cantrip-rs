use cantrip_api::*;
use cantrip_mechanics::effects::{creatures_you_control_get_and_gain, return_this_to_hand};
use cantrip_mechanics::triggers::{CARTOUCHE_YOU_CONTROL_ENTERS, THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this enchantment enters, creatures you control get +2/+1 and gain vigilance until end of turn." (CR 611.2a): the
/// creatures you control at resolution, the bonus and vigilance lasting until the cleanup step.
/// "When a Cartouche you control enters, return this enchantment to its owner's hand." (CR 603.6a, 400.7).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            creatures_you_control_get_and_gain::<2, 1, { Keywords::of(&[Keyword::Vigilance]).0 }>,
            "When this enchantment enters, creatures you control get +2/+1 and gain vigilance until end of turn.",
        ),
        triggered(CARTOUCHE_YOU_CONTROL_ENTERS, return_this_to_hand, "When a Cartouche you control enters, return this enchantment to its owner's hand."),
    ],
    ..oracle::TRIAL_OF_SOLIDARITY
};
