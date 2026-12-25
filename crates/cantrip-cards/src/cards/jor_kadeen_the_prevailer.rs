use cantrip_api::*;
use cantrip_mechanics::statics::{artifacts_you_control, plus_pt, your_creatures};
use cantrip_oracle as oracle;

/// Metalcraft (CR 207.2c) on the creatures of Jor Kadeen's controller: "Creatures you control get +3/+0 as long as you control three or
/// more artifacts" (CR 613.4c). Jor is one of those creatures.
fn your_creatures_with_metalcraft(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    your_creatures(q, source, affected, so_far) && artifacts_you_control(q, source) >= 3
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        your_creatures_with_metalcraft,
        plus_pt::<3, 0>,
        "Metalcraft \u{2014} Creatures you control get +3/+0 as long as you control three or more artifacts.",
    )],
    ..oracle::JOR_KADEEN_THE_PREVAILER
};
