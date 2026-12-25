use cantrip_api::*;
use cantrip_mechanics::statics::{creatures_enchanted_player_controls, plus_pt};
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::PLAYER),
    statics: &[static_ability(Layer::PtModify, creatures_enchanted_player_controls, plus_pt::<-1, -1>, "Creatures enchanted player controls get -1/-1.")],
    ..oracle::CURSE_OF_DEATHS_HOLD
};
