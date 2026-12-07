use cantrip_api::*;
use cantrip_mechanics::effects::{counters_on, creatures_on_the_battlefield};
use cantrip_oracle as oracle;

/// "Destroy all creatures with no counters on them." Every creature, whoever controls it, that has no counter of any kind
/// on it as the spell resolves (CR 122.1) is destroyed at once (CR 701.8a, 608.2c, 101.4); regeneration and indestructible
/// are the verb's business.
fn destroy_counterless_creatures(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let doomed: Vec<ObjectId> = creatures_on_the_battlefield(g).into_iter().filter(|&id| counters_on(g, id) == 0).collect();
    g.destroy_all(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], destroy_counterless_creatures),
    ..oracle::DAMNING_VERDICT
};
