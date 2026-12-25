use cantrip_api::*;
use cantrip_mechanics::statics::{artifacts_you_control, have_shroud, your_artifacts};
use cantrip_oracle as oracle;

/// Metalcraft (CR 207.2c) on the artifacts of the Archangel's controller: "Artifacts you control have shroud as long as you control three
/// or more artifacts" (CR 613.1f, 702.18). The Archangel's controller's artifacts are chosen as the earlier layers left them.
fn your_artifacts_with_metalcraft(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    your_artifacts(q, source, affected, so_far) && artifacts_you_control(q, source) >= 3
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        your_artifacts_with_metalcraft,
        have_shroud,
        "Metalcraft \u{2014} Artifacts you control have shroud as long as you control three or more artifacts.",
    )],
    ..oracle::INDOMITABLE_ARCHANGEL
};
