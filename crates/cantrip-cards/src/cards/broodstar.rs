use cantrip_api::*;
use cantrip_mechanics::{affinity, lands};
use cantrip_oracle as oracle;

/// "Broodstar's power and toughness are each equal to the number of artifacts you control" (CR 604.3, layer 7a): a
/// characteristic-defining ability, so it works in every zone, counting its controller's artifacts (`lands::count_you_control`).
fn power_and_toughness_are_artifacts_you_control(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let artifacts = lands::count_you_control(q, source, &|c| c.is(CardType::Artifact));
    chars.power = Some(artifacts);
    chars.toughness = Some(artifacts);
}

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[affinity::for_artifacts],
    statics: &[characteristic_defining(
        Layer::PtDefine,
        power_and_toughness_are_artifacts_you_control,
        "Broodstar's power and toughness are each equal to the number of artifacts you control.",
    )
    .lost_pt(0, 0)],
    ..oracle::BROODSTAR
};
