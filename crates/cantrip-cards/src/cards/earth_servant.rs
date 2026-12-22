use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_mechanics::statics::itself;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::PtModify, itself, lands::plus_per_subtype_you_control::<{ lands::sub(Subtype::Mountain) }, false, 0, 1>, "This creature gets +0/+1 for each Mountain you control."),
    ],
    ..oracle::EARTH_SERVANT
};
