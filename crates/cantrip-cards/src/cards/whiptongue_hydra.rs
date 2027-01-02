use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, destroy all creatures with flying. Put a +1/+1 counter on this creature for each creature
/// destroyed this way" (CR 603.6a, 701.8a, 608.2c): every creature with flying on the battlefield is destroyed at once, whoever
/// controls it, and the counters are the number that really left the battlefield (CR 701.8a): a creature that is
/// indestructible or regenerates stays and adds no counter. The Hydra itself has reach, not flying, so it is never among them.
fn destroy_all_flyers_then_counter_each(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let doomed: Vec<ObjectId> = effects::creatures_on_the_battlefield(g)
        .into_iter()
        .filter(|&id| g.chars(id).keywords.has(Keyword::Flying))
        .collect();
    let destroyed = g.destroy_all(&doomed);
    g.end_sentence();
    g.add_counters(item.object, CounterKind::PlusOne, destroyed.count() as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        destroy_all_flyers_then_counter_each,
        "When this creature enters, destroy all creatures with flying. Put a +1/+1 counter on this creature for each creature destroyed this way.",
    )],
    ..oracle::WHIPTONGUE_HYDRA
};
