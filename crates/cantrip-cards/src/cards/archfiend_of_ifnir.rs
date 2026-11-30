use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "Put a -1/-1 counter on each creature your opponents control": one instruction, so the counters go on together
/// (CR 608.2c, 603.2c).
fn shrink_opponents_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    let puts: Vec<(ObjectId, CounterKind, i32)> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| g.chars(id).is(CardType::Creature) && opponents.contains(&g.controller(id)))
        .map(|id| (id, CounterKind::MinusOne, 1))
        .collect();
    g.add_counters_together(&puts);
    Ok(())
}

/// "Whenever you cycle or discard another card": cycling discards the card (CR 702.29a), so the one discard event
/// triggers it once for a cycled card (CR 702.29d). The ability works on the battlefield only, where this creature is
/// never the card discarded, so "another" needs no check of its own.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOU_DISCARD,
            shrink_opponents_creatures,
            "Whenever you cycle or discard another card, put a -1/-1 counter on each creature your opponents control.",
        ),
        triggers::cycling(mana("{2}"), "Cycling {2} ({2}, Discard this card: Draw a card.)"),
    ],
    ..oracle::ARCHFIEND_OF_IFNIR
};
