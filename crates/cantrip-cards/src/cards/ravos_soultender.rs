use cantrip_api::*;
use cantrip_mechanics::statics::{other_creatures_you_control, plus_pt};
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::PtModify, other_creatures_you_control, plus_pt::<1, 1>, "Other creatures you control get +1/+1.")],
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        effects::may_return_first_target_to_hand,
        "At the beginning of your upkeep, you may return target creature card from your graveyard to your hand.",
    )
    .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD])],
    ..oracle::RAVOS_SOULTENDER
};
