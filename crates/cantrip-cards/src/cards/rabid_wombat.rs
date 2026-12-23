use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(
            Layer::PtModify,
            statics::itself,
            statics::plus_per_aura_attached::<2, 2>,
            "This creature gets +2/+2 for each Aura attached to it.",
        ),
    ],
    ..oracle::RABID_WOMBAT
};
