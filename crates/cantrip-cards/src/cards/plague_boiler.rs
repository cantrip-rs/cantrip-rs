use cantrip_api::*;
use cantrip_mechanics::{choose, triggers};
use cantrip_oracle as oracle;

/// "Put a plague counter on this artifact" (CR 122.1).
fn put_a_plague_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_counters(item.object, CounterKind::Plague, 1);
    Ok(())
}

const PUT: u8 = 0;
const REMOVE: u8 = 1;

/// "Put a plague counter on this artifact or remove a plague counter from it" (CR 608.2d): chosen as the ability resolves, and with no
/// counter on it, or where none can be put on it (Solemnity, CR 101.2), there is at most one thing to do. Nothing is asked once Plague
/// Boiler has left the battlefield, or while it is phased out (CR 702.26b).
fn put_or_remove_a_plague_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !g.is_on_battlefield(item.object) {
        return Ok(());
    }
    let card = item.ability.card;
    let removable = g.obj(item.object).counters(CounterKind::Plague) > 0;
    let can_take_one = !g.counters_banned(item.object, g.controller(item.object), CounterKind::Plague);
    if removable && (!can_take_one || choose::one_of(g, item.controller, item.object, vec![Label::Card(card, PUT), Label::Card(card, REMOVE)])? == REMOVE) {
        g.remove_counters(item.object, CounterKind::Plague, 1);
        return Ok(());
    }
    put_a_plague_counter(g, item)
}

/// "When this artifact has three or more plague counters on it": a state trigger (CR 603.8).
fn three_or_more_plague_counters(q: &dyn Query, asker: &Asker) -> bool {
    q.obj(asker.source).counters(CounterKind::Plague) >= 3
}

/// "Sacrifice it. If you do, destroy all nonland permanents." (CR 701.21a, 608.2c, 701.8): it is sacrificed however many counters it has
/// by then, and nothing is destroyed if it can't be, being gone or another player's.
fn sacrifice_it_to_destroy_all_nonland_permanents(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.sacrifice(item.controller, &[item.object]).is_empty() {
        return Ok(());
    }
    g.end_sentence();
    let nonland: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| !g.chars(id).is(CardType::Land)).collect();
    g.destroy_all(&nonland);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::YOUR_UPKEEP, put_a_plague_counter, "At the beginning of your upkeep, put a plague counter on this artifact."),
        ability(cost("{1}{B}{G}"), put_or_remove_a_plague_counter, "{1}{B}{G}: Put a plague counter on this artifact or remove a plague counter from it."),
        state_triggered(
            three_or_more_plague_counters,
            sacrifice_it_to_destroy_all_nonland_permanents,
            "When this artifact has three or more plague counters on it, sacrifice it. If you do, destroy all nonland permanents.",
        ),
    ],
    labels: &["Put a plague counter on it", "Remove a plague counter from it"],
    ..oracle::PLAGUE_BOILER
};
