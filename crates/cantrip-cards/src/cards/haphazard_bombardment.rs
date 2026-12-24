use cantrip_api::*;
use cantrip_mechanics::{choose, library, select, triggers};
use cantrip_oracle as oracle;

/// The permanents you don't control that have an aim counter on them: "those permanents" of the end-step trigger.
fn aimed_permanents_you_dont_control(q: &dyn Query, you: PlayerId) -> Vec<ObjectId> {
    q.state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| q.obj(id).controller != you && q.state().obj(id).counters(CounterKind::Aim) > 0)
        .collect()
}

/// "Choose four nonenchantment permanents you don't control and put an aim counter on each of them" (CR 608.2d): the
/// controller chooses as many as they can, up to four, as the ability resolves; each chosen permanent gets an aim counter.
fn choose_four_and_aim(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let candidates: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| g.obj(id).controller != you && !g.chars(id).is(CardType::Enchantment))
        .collect();
    let chosen = choose::select(
        g,
        you,
        item.object,
        Purpose::Choose,
        candidates,
        select::cards(select::as_many_as_can(4)),
    )?;
    let puts: Vec<(ObjectId, CounterKind, i32)> = chosen.into_iter().map(|id| (id, CounterKind::Aim, 1)).collect();
    g.add_counters_together(&puts);
    Ok(())
}

/// "Destroy one of those permanents at random" (CR 701.8): drawn from the game's own generator (`library::random_of`) among those
/// without indestructible, if any (the rulings, 2018-04-27).
fn destroy_one_aimed_at_random(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut aimed = aimed_permanents_you_dont_control(g, item.controller);
    aimed.retain(|&id| !g.chars(id).has(Keyword::Indestructible));
    if let Some(doomed) = library::random_of(g, &aimed) {
        g.destroy_all(&[doomed]);
    }
    Ok(())
}

/// "If two or more permanents you don't control have an aim counter on them" (CR 603.4): asked as it would trigger and again as
/// it resolves. Those with indestructible count.
fn two_or_more_aimed_you_dont_control(q: &dyn Query, asker: &Asker) -> bool {
    aimed_permanents_you_dont_control(q, asker.controller).len() >= 2
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            choose_four_and_aim,
            "When this enchantment enters, choose four nonenchantment permanents you don't control and put an aim counter on each of them.",
        ),
        triggered(
            triggers::YOUR_END_STEP,
            destroy_one_aimed_at_random,
            "At the beginning of your end step, if two or more permanents you don't control have an aim counter on them, destroy one of those permanents at random.",
        )
        .condition(two_or_more_aimed_you_dont_control),
    ],
    ..oracle::HAPHAZARD_BOMBARDMENT
};
