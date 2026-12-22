use cantrip_api::*;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

/// "... put X -1/-1 counters on up to one target creature that player controls, where X is the greatest mana value among
/// cards in your graveyard": X is read as the ability resolves (CR 608.2h), whatever was targeted, and each target still
/// legal gets X counters (CR 122.1).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = g
        .state()
        .zone(Zone::graveyard(item.controller))
        .iter()
        .map(|&id| g.mana_value(id))
        .max()
        .unwrap_or(0) as i32;
    let puts: Vec<(ObjectId, CounterKind, i32)> = targets::legal_objects(g, item).into_iter().map(|id| (id, CounterKind::MinusOne, x)).collect();
    g.add_counters_together(&puts);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effect,
        "When Hapatra enters, for each opponent, put X -1/-1 counters on up to one target creature that player controls, where X is the greatest mana value among cards in your graveyard.",
    )
    .targets(&[targets::UP_TO_ONE_CREATURE_OF_EACH_OPPONENT])],
    ..oracle::HAPATRA_THE_DESERT_FANG
};
