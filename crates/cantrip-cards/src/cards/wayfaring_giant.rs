use cantrip_api::*;
use cantrip_mechanics::{domain::plus_pt_per_type, statics::itself};
use cantrip_oracle as oracle;

/// "Domain \u{2014} This creature gets +1/+1 for each basic land type among lands you control." (CR 305.6, 613.4c).
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        itself,
        plus_pt_per_type::<1, 1>,
        "Domain \u{2014} This creature gets +1/+1 for each basic land type among lands you control.",
    )],
    ..oracle::WAYFARING_GIANT
};
