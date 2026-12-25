use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    instant_activation: &[statics::equip_ability_you_activate],
    ..oracle::LEONIN_SHIKARI
};
