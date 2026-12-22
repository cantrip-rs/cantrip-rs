use cantrip_api::*;
use cantrip_mechanics::statics::{creature_tokens, plus_pt};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::PtModify, creature_tokens, plus_pt::<-2, -2>, "Creature tokens get -2/-2.")],
    ..oracle::VIRULENT_PLAGUE
};
