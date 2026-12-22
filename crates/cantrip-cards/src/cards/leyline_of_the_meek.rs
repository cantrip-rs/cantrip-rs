use cantrip_api::*;
use cantrip_mechanics::statics::{BEGIN_ON_THE_BATTLEFIELD, creature_tokens, plus_pt};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    opening_hand: Some(BEGIN_ON_THE_BATTLEFIELD),
    statics: &[static_ability(Layer::PtModify, creature_tokens, plus_pt::<1, 1>, "Creature tokens get +1/+1.")],
    ..oracle::LEYLINE_OF_THE_MEEK
};
