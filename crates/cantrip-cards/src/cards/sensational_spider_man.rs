use cantrip_api::*;
use cantrip_mechanics::{choose, effects, select, targets, triggers::THIS_ATTACKS_SUBJECT};
use cantrip_oracle as oracle;

/// "Then you may remove up to three stun counters from among all permanents. Draw cards equal to the number of stun counters
/// removed this way." (CR 122.1, 608.2c, 608.2d) Its controller chooses one permanent at a time, and each choice may be none,
/// so no more than three come off, and only stun counters are taken. One that can't be removed (Fear of
/// Sleep Paralysis) isn't offered, and nothing is asked when there is none to remove.
fn remove_up_to_three_stun_counters_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let mut removed = 0u32;
    while removed < 3 {
        let with_stun: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| g.state().obj(id).counters(CounterKind::Stun) > 0 && g.can_remove_counters(id, CounterKind::Stun)).collect();
        if with_stun.is_empty() {
            break;
        }
        let Some(&chosen) = choose::select(g, you, item.object, Purpose::Choose, with_stun, Selection::of(select::up_to(1), &[]))?.first() else { break };
        g.remove_counters(chosen, CounterKind::Stun, 1);
        removed += 1;
    }
    g.draw(you, removed);
    Ok(())
}

/// "Tap target creature defending player controls and put a stun counter on it. Then you may remove up to three stun counters
/// from among all permanents. Draw cards equal to the number of stun counters removed this way."
fn tap_and_stun_then_remove_up_to_three_stun_counters_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::tap_and_stun::<1>(g, item)?;
    remove_up_to_three_stun_counters_and_draw(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS_SUBJECT,
        tap_and_stun_then_remove_up_to_three_stun_counters_and_draw,
        "Whenever Sensational Spider-Man attacks, tap target creature defending player controls and put a stun counter on it. Then you may remove up to three stun counters from among all permanents. Draw cards equal to the number of stun counters removed this way.",
    )
    .targets(&[targets::CREATURE_DEFENDING_PLAYER_CONTROLS])],
    ..oracle::SENSATIONAL_SPIDER_MAN
};
