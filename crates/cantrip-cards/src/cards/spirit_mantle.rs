use cantrip_api::*;
use cantrip_mechanics::{attach, protection, statics, targets};
use cantrip_oracle as oracle;

/// "Enchant creature" (CR 303.4a) and "Enchanted creature gets +1/+1 and has protection from creatures." (CR 613.4c, 702.16a): the
/// +1/+1 is `plus_pt` on the attached creature; the protection is `enchanted_from_creatures`, one static per layer.
pub static CARD: CardDef = CardDef {
    statics: &[
        protection::enchanted_from_creatures("Enchanted creature gets +1/+1 and has protection from creatures."),
        static_ability(
            Layer::PtModify,
            attach::attached_object,
            statics::plus_pt::<1, 1>,
            "Enchanted creature gets +1/+1 and has protection from creatures.",
        )
        .continues(),
    ],
    enchant: Some(targets::CREATURE),
    ..oracle::SPIRIT_MANTLE
};
