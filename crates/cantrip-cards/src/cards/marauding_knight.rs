use cantrip_api::*;
use cantrip_mechanics::{protection, statics};
use cantrip_oracle as oracle;

/// "Protection from white" (CR 702.16a) and "This creature gets +1/+1 for each Plains your opponents control" (CR 613.4c,
/// layer 7c): the Plains are counted as the layers stand, so a Plains that comes under an opponent's control later counts too.
pub static CARD: CardDef = CardDef {
    statics: &[
        protection::from::<{ Color::White as u8 }>("Protection from white"),
        static_ability(
            Layer::PtModify,
            statics::itself,
            statics::plus_one_for_each_subtype_your_opponents_control::<{ Subtype::Plains as u16 }>,
            "This creature gets +1/+1 for each Plains your opponents control.",
        ),
    ],
    ..oracle::MARAUDING_KNIGHT
};
