use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever you attack with one or more creatures with counters on them" (CR 508.1m, 603.2): one trigger for the declaration
/// if any creature it declared has a counter of any kind on it (CR 122.1). A creature put onto the battlefield attacking
/// afterwards is not declared (CR 508.4), so it is not counted.
fn you_attack_with_a_creature_with_counters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::AttackersDeclared { player, .. } = event else { return None };
    if *player != me.controller {
        return None;
    }
    if q.state().attackers.iter().any(|a| q.state().obj(a.id).has_counters()) { Fired::PLAIN } else { None }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKERS_DECLARED, you_attack_with_a_creature_with_counters),
        |g, item| effects::draw(g, item, 1),
        "Whenever you attack with one or more creatures with counters on them, draw a card.",
    )],
    ..oracle::METROPOLIS_ANGEL
};
