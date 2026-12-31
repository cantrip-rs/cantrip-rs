use cantrip_api::*;
use cantrip_mechanics::{protection, statics};
use cantrip_oracle as oracle;

/// "Protection from white" (CR 702.16) and "This creature gets +2/+0 as long as it's attacking." (CR 506.4, 613.4c).
pub static CARD: CardDef = CardDef {
    statics: &[
        protection::from::<{ Color::White as u8 }>("Protection from white"),
        static_ability(Layer::PtModify, statics::itself_while_attacking, statics::plus_pt::<2, 0>, "This creature gets +2/+0 as long as it's attacking."),
    ],
    ..oracle::UNCHAINED_BERSERKER
};
