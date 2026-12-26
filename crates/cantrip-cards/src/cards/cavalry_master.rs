use cantrip_api::*;
use cantrip_mechanics::{flanking, statics};
use cantrip_oracle as oracle;

/// "Other creatures you control with flanking" (CR 613.1f): the creatures `statics::other_creatures_you_control` takes that have
/// flanking when this layer reaches them, whether they printed it or another effect gave it.
fn other_creatures_you_control_with_flanking(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    statics::other_creatures_you_control(view, source, affected, so_far) && so_far.abilities().any(|a| matches!(view.cards().ability(a), AbilityDef::Triggered(t) if t.flanking))
}

/// "Other creatures you control with flanking have flanking." (CR 613.1f, 702.25a): the granted ability is the one `flanking::TRIGGER`
/// prints, so each instance triggers separately.
pub static CARD: CardDef = CardDef {
    abilities: &[flanking::TRIGGER],
    delayed: &[flanking::TRIGGER],
    statics: &[static_ability(
        Layer::Ability,
        other_creatures_you_control_with_flanking,
        statics::grant_delayed_ability,
        "Other creatures you control with flanking have flanking.",
    )],
    ..oracle::CAVALRY_MASTER
};
