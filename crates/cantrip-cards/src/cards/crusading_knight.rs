use cantrip_api::*;
use cantrip_mechanics::{protection, statics};
use cantrip_oracle as oracle;

/// "Protection from black" (CR 702.16a) and "This creature gets +1/+1 for each Swamp your opponents control" (CR 613.4c, layer
/// 7c): the Swamps are counted as the layers stand, so a Swamp that comes under an opponent's control later counts too.
pub static CARD: CardDef = CardDef {
    statics: &[
        protection::from::<{ Color::Black as u8 }>("Protection from black"),
        static_ability(
            Layer::PtModify,
            statics::itself,
            statics::plus_one_for_each_subtype_your_opponents_control::<{ Subtype::Swamp as u16 }>,
            "This creature gets +1/+1 for each Swamp your opponents control.",
        ),
    ],
    ..oracle::CRUSADING_KNIGHT
};
