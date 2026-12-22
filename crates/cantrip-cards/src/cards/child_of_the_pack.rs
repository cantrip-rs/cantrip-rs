use cantrip_api::*;
use cantrip_mechanics::{statics, tokens};
use cantrip_oracle as oracle;

/// The nightbound face, Savage Packmate: "Other creatures you control get +1/+0." (CR 613.4c): a layer-7c static on the
/// other creatures you control, not on this creature. Trample and nightbound come from the card's JSON.
pub static BACK: CardDef = CardDef {
    statics: &[static_ability(Layer::PtModify, statics::other_creatures_you_control, statics::plus_pt::<1, 0>, "Other creatures you control get +1/+0.")],
    ..oracle::SAVAGE_PACKMATE
};

/// The daybound face: the activated Wolf maker, "{2}{R}{G}: Create a 2/2 green Wolf creature token." Daybound is the core's.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}{R}{G}"), tokens::create_a_wolf, "{2}{R}{G}: Create a 2/2 green Wolf creature token.")],
    back: Some(&BACK),
    ..oracle::CHILD_OF_THE_PACK
};

pub static EXTRA: &[&CardDef] = &[&tokens::WOLF];
