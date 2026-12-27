use cantrip_api::*;
use cantrip_mechanics::statics::{other_creatures_you_control, plus_pt};
use cantrip_oracle as oracle;

/// "Other creatures you control with defender" (CR 613.1f, 613.4c, 702.3): defender is asked of the creature as layer 6 left
/// it, so one that has lost the ability is not among them, and one only allowed to attack as though it didn't have it is.
fn other_creatures_you_control_with_defender(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    other_creatures_you_control(q, source, affected, so_far) && so_far.has(Keyword::Defender)
}

/// Defender is a core keyword read from its characteristics.
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        other_creatures_you_control_with_defender,
        plus_pt::<0, 2>,
        "Other creatures you control with defender get +0/+2.",
    )],
    ..oracle::STALWART_SHIELD_BEARERS
};
