use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, domain::plus_pt_per_type, targets};
use cantrip_oracle as oracle;

/// "Enchant creature. Domain \u{2014} Enchanted creature gets +1/+1 for each basic land type among lands you control." (CR 303.4, 305.6, 613.4c).
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[static_ability(
        Layer::PtModify,
        attached_object,
        plus_pt_per_type::<1, 1>,
        "Domain \u{2014} Enchanted creature gets +1/+1 for each basic land type among lands you control.",
    )],
    ..oracle::STRENGTH_OF_UNITY
};
