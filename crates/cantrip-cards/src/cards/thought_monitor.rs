use cantrip_api::*;
use cantrip_mechanics::affinity;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "When this creature enters, draw two cards" (CR 603.6a, 121.1).
fn draw_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 2)
}

pub static CARD: CardDef = CardDef {
    // "Affinity for artifacts" (CR 702.41a).
    own_cost_changes: &[affinity::for_artifacts],
    abilities: &[triggered(THIS_ENTERS, draw_two, "When this creature enters, draw two cards.")],
    ..oracle::THOUGHT_MONITOR
};
