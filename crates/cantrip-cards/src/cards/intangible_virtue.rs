use cantrip_api::*;
use cantrip_mechanics::statics::{have_vigilance, plus_pt, your_creature_tokens};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::PtModify, your_creature_tokens, plus_pt::<1, 1>, "Creature tokens you control get +1/+1 and have vigilance."),
        static_ability(Layer::Ability, your_creature_tokens, have_vigilance, "Creature tokens you control get +1/+1 and have vigilance."),
    ],
    ..oracle::INTANGIBLE_VIRTUE
};
