use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Whenever one or more creatures block" (CR 509.3, 603.2c): once for a declaration of blockers, by the first event of each
/// creature that blocks (`Event::Blocks`).
fn a_creature_blocks(_: &dyn Query, _: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Blocks { declared: true, .. } => Fired::PLAIN,
        _ => None,
    }
}

/// Every blocking creature, or every attacking creature that was blocked, as the ability resolves: each player sacrifices their own,
/// all at once (CR 701.21a, 608.2f).
fn flip_for_blockers_or_blocked(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let won = g.flip_coin(item.controller);
    g.end_sentence();
    let creatures: Vec<ObjectId> = g.state().battlefield().to_vec();
    let sacrificed: Vec<(PlayerId, ObjectId)> = creatures
        .into_iter()
        .filter(|&id| if won { g.is_blocking(id) } else { g.is_blocked(id) })
        .map(|id| (g.controller(id), id))
        .collect();
    g.sacrifice_each(&sacrificed);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(when(EventMask::BLOCKS, a_creature_blocks), flip_for_blockers_or_blocked,
        "Whenever one or more creatures block, flip a coin. If you win the flip, each blocking creature is sacrificed by its controller. If you lose the flip, each blocked creature is sacrificed by its controller.")
        .once_per_batch()],
    ..oracle::TIDE_OF_WAR
};
