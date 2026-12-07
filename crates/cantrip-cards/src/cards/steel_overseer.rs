use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{T}: Put a +1/+1 counter on each artifact creature you control." (CR 122.1, 608.2): the permanents that are both an artifact and a
/// creature (CR 205.2a) among those its controller controls as the ability resolves, Steel Overseer itself among them if it still is
/// one, all at once (`effects::counters_on_each`: one event, CR 603.2c). If it has left the battlefield, the others still get theirs.
fn put_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let objects: Vec<ObjectId> = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| g.chars(id).is(CardType::Artifact) && g.chars(id).is(CardType::Creature))
        .collect();
    effects::counters_on_each(g, &objects, CounterKind::PlusOne, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{T}"), put_counters, "{T}: Put a +1/+1 counter on each artifact creature you control.")],
    ..oracle::STEEL_OVERSEER
};
