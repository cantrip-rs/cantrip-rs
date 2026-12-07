use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "When this creature enters, destroy all artifacts and enchantments. Put a +1/+1 counter on this creature for each
/// permanent destroyed this way" (CR 701.8a, 608.2c): every artifact and enchantment goes at once (an artifact enchantment
/// once); the counters count what was actually destroyed - not an indestructible permanent nor one a regeneration shield
/// saved, but a permanent a replacement effect sent elsewhere (Rest in Peace) still counts (the official ruling).
fn destroy_artifacts_and_enchantments_then_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let doomed: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| g.chars(id).is(CardType::Artifact) || g.chars(id).is(CardType::Enchantment))
        .collect();
    let destroyed = g.destroy_all(&doomed).count();
    g.add_counters(item.object, CounterKind::PlusOne, destroyed as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        destroy_artifacts_and_enchantments_then_counters,
        "When this creature enters, destroy all artifacts and enchantments. Put a +1/+1 counter on this creature for each permanent destroyed this way.",
    )],
    ..oracle::BANE_OF_PROGRESS
};
