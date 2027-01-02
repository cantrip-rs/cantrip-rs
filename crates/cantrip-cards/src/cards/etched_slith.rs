use cantrip_api::*;
use cantrip_mechanics::{choose, effects, targets, triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("RemoveACounter", "remove a counter?", "", "Remove a counter", "Keep it");

/// "Another target permanent or opponent" (CR 115.1, 115.3): any permanent but the Slith, or an opponent, with counters or not.
fn another_permanent_or_opponent(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    match t {
        Target::Object(id) => id != asker.source && targets::permanent(q, id),
        _ => (targets::OPPONENT.filter)(q, asker, t),
    }
}

/// "Put a +1/+1 counter on it. When you do, ..." (CR 122.1, 603.12): the reflexive ability triggers once for each +1/+1
/// counter actually put on it (Doubling Season, the ruling), and none if it can't get one or has left the battlefield.
fn grow(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !targets::permanent(g, item.object) {
        return Ok(());
    }
    let before = g.obj(item.object).counters(CounterKind::PlusOne);
    g.add_counters(item.object, CounterKind::PlusOne, 1);
    let put = g.obj(item.object).counters(CounterKind::PlusOne) - before;
    let this = g.card_id(&CARD);
    for _ in 0..put {
        g.reflexive_trigger(item.object, item.controller, AbilityRef::delayed(this, 0), Target::None);
    }
    Ok(())
}

/// "You may remove a counter from another target permanent or opponent." (CR 122.1, 608.2d): the controller chooses which kind
/// (the ruling), and nothing is asked of a target with no counter.
fn remove_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(permanent) = targets::object(g, item, 0) {
        if CounterKind::ALL.iter().any(|&k| g.obj(permanent).counters(k) > 0 && g.can_remove_counters(permanent, k)) && effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
            if let Some(kind) = g.choose_counter_kind_to_remove(item.controller, item.object, permanent, None)? {
                g.remove_counters(permanent, kind, 1);
            }
        }
    } else {
        // Resolving with its one target gone, the ability never gets here (CR 608.2b).
        let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
        let kinds: Vec<PlayerCounter> = PlayerCounter::ALL.into_iter().filter(|k| k.on(g.state().player(player)) > 0).collect();
        if !kinds.is_empty() && effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
            let kind = match kinds.as_slice() {
                [only] => *only,
                _ => {
                    let this = g.card_id(&CARD);
                    let labels = kinds.iter().map(|&k| Label::Card(this, k as u8)).collect();
                    kinds[choose::one_of(g, item.controller, item.object, labels)? as usize]
                }
            };
            g.remove_player_counters(player, kind, 1);
        }
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        grow,
        "Whenever this creature deals combat damage to a player, put a +1/+1 counter on it. When you do, you may remove a counter from another target permanent or opponent.",
    )],
    delayed: &[delayed_trigger(remove_one, "When you do, you may remove a counter from another target permanent or opponent.")
        .targets(&[target(another_permanent_or_opponent)])],
    // By `PlayerCounter`'s order, for the choice of which kind to take from a player.
    labels: &["Poison counter", "Energy counter", "Experience counter", "Rad counter", "Contract counter"],
    ..oracle::ETCHED_SLITH
};
