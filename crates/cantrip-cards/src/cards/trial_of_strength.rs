use cantrip_api::*;
use cantrip_mechanics::effects::return_this_to_hand;
use cantrip_mechanics::tokens;
use cantrip_mechanics::triggers::{CARTOUCHE_YOU_CONTROL_ENTERS, THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this enchantment enters, create a 4/2 green Beast creature token." (CR 111.1): the token comes under the controller of
/// the trigger.
/// "When a Cartouche you control enters, return this enchantment to its owner's hand." (CR 603.6a, 400.7).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            |g, item| tokens::create(g, item.controller, &tokens::BEAST_4_2, 1).map(drop),
            "When this enchantment enters, create a 4/2 green Beast creature token.",
        ),
        triggered(CARTOUCHE_YOU_CONTROL_ENTERS, return_this_to_hand, "When a Cartouche you control enters, return this enchantment to its owner's hand."),
    ],
    ..oracle::TRIAL_OF_STRENGTH
};

pub static EXTRA: &[&CardDef] = &[&tokens::BEAST_4_2];
