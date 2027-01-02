use cantrip_api::*;
use cantrip_mechanics::{lands, statics};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        statics::itself,
        statics::plus_per_other_subtype_you_control::<{ lands::sub(Subtype::Giant) }, 4, 4>,
        "This creature gets +4/+4 for each other Giant you control.",
    )],
    ..oracle::BORDERLAND_BEHEMOTH
};
