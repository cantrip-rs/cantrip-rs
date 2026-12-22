use cantrip_api::*;
use cantrip_mechanics::statics::{other_creatures_of_subtype_you_control, plus_pt};
use cantrip_mechanics::{lands, statics};
use cantrip_oracle as oracle;

/// "Other Merfolk creatures you control get +1/+1 and have islandwalk." One static ability, one effect in two layers (CR 613.6):
/// islandwalk in layer 6 (CR 613.1f, 702.14), +1/+1 in layer 7c (CR 613.4c) to the same objects. "Other" excludes the Trident
/// itself, "you control" its controller's permanents, and "creatures" the permanents the earlier layers made creatures
/// (CR 205.3m). Lord of Atlantis prints the same islandwalk; islandwalk stops a block only while the defending player controls
/// an Island (CR 702.14c), read from the Trident's own text through `lands::sub`.
const TEXT: &str = "Other Merfolk creatures you control get +1/+1 and have islandwalk.";

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(
            Layer::Ability,
            other_creatures_of_subtype_you_control::<{ lands::sub(Subtype::Merfolk) }>,
            statics::have_landwalk::<{ lands::sub(Subtype::Island) }>,
            TEXT,
        ),
        static_ability(
            Layer::PtModify,
            other_creatures_of_subtype_you_control::<{ lands::sub(Subtype::Merfolk) }>,
            plus_pt::<1, 1>,
            TEXT,
        )
        .continues(),
    ],
    ..oracle::MASTER_OF_THE_PEARL_TRIDENT
};
