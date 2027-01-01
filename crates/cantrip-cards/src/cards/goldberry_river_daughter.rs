use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Move a counter of each kind not on Goldberry from another target permanent you control onto Goldberry." (CR 122.5,
/// 608.2b, 608.2h): the kinds are those the target has and Goldberry has none of as the ability resolves, one counter of
/// each, moved together. A kind Goldberry can't have put on her stays where it is.
fn move_the_kinds_goldberry_lacks(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(from) = targets::object(g, item, 0) else { return Ok(()) };
    let onto = item.object;
    let moves: Vec<_> = CounterKind::ALL
        .into_iter()
        .filter(|&kind| g.obj(from).counters(kind) > 0 && g.obj(onto).counters(kind) == 0)
        .map(|kind| (from, onto, kind, 1))
        .collect();
    g.move_counters_together(&moves);
    Ok(())
}

/// "Move one or more counters from Goldberry onto another target permanent you control. If you do, draw a card." (CR 122.5,
/// 608.2d, 118.12): her controller chooses which of her counters, any kinds and numbers, at least one where one can be moved.
/// A kind the target can't have put on it, or that can't be removed from her, isn't offered. The first counter is asked for alone, so that none can't be chosen,
/// then any number more; all move together. A card is drawn only if a counter moved.
fn move_one_or_more_counters_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(onto) = targets::object(g, item, 0) else { return Ok(()) };
    let from = item.object;
    if !g.is_on_battlefield(from) {
        return Ok(());
    }
    let receiver = g.controller(onto);
    let mut pools: Vec<CounterPool> = CounterKind::ALL
        .into_iter()
        .filter_map(|kind| {
            let count = g.obj(from).counters(kind);
            (count > 0 && !g.counters_banned(onto, receiver, kind) && g.can_remove_counters(from, kind)).then_some(CounterPool { object: from, kind, count: count as u32 })
        })
        .collect();
    if pools.is_empty() {
        return Ok(());
    }
    let ask = RequestKind::RemoveCounters { source: item.object, pools: pools.clone(), total: 1, up_to: false, onto: Some(onto) };
    let Answer::Counters(mut chosen) = g.ask(item.controller, ask)? else { return Ok(()) };
    for &(_, kind, n) in &chosen {
        if let Some(pool) = pools.iter_mut().find(|pool| pool.kind == kind) {
            pool.count -= n;
        }
    }
    pools.retain(|pool| pool.count > 0);
    if !pools.is_empty() {
        let total = pools.iter().map(|pool| pool.count).sum();
        let ask = RequestKind::RemoveCounters { source: item.object, pools, total, up_to: true, onto: Some(onto) };
        let Answer::Counters(more) = g.ask(item.controller, ask)? else { return Ok(()) };
        chosen.extend(more);
    }
    let moves: Vec<_> = chosen.into_iter().map(|(object, kind, n)| (object, onto, kind, n as i32)).collect();
    if g.move_counters_together(&moves) > 0 {
        g.end_sentence();
        g.draw(item.controller, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, move_the_kinds_goldberry_lacks, "{T}: Move a counter of each kind not on Goldberry from another target permanent you control onto Goldberry.")
            .targets(&[targets::ANOTHER_PERMANENT_YOU_CONTROL]),
        ability(
            cost("{U}, {T}"),
            move_one_or_more_counters_and_draw,
            "{U}, {T}: Move one or more counters from Goldberry onto another target permanent you control. If you do, draw a card.",
        )
        .targets(&[targets::ANOTHER_PERMANENT_YOU_CONTROL]),
    ],
    ..oracle::GOLDBERRY_RIVER_DAUGHTER
};
