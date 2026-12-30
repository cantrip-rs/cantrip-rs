use cantrip_api::*;
use cantrip_mechanics::history::convoking_creatures_on_the_battlefield;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "Put a flying counter on each creature that convoked it" (CR 122.1b, 702.51c): the convokers that are still creatures on the
/// battlefield get one each, put at once; one that has left is a new object wherever it went (CR 400.7) and gets none.
fn flying_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let puts: Vec<(ObjectId, CounterKind, i32)> = convoking_creatures_on_the_battlefield(g, item.object)
        .into_iter()
        .map(|creature| (creature, CounterKind::Flying, 1))
        .collect();
    g.add_counters_together(&puts);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        flying_counters,
        "When this creature enters, put a flying counter on each creature that convoked it.",
    )],
    ..oracle::ZEPHYR_SINGER
};
