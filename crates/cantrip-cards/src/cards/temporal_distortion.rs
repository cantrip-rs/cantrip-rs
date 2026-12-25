use cantrip_api::*;
use cantrip_mechanics::triggers::EACH_PLAYERS_UPKEEP;
use cantrip_oracle as oracle;

/// "Whenever a creature or land becomes tapped" (CR 701.26a, 603.2): by any means and whoever controls it; the permanent is the
/// subject. A creature or land that enters tapped did not become tapped (CR 603.2e), so only a tap event counts.
fn creature_or_land_becomes_tapped(q: &dyn Query, _: ObjectId, event: &Event) -> Option<Fired> {
    let Event::Tapped { permanent, .. } = event else { return None };
    let chars = q.chars(*permanent);
    if chars.is(CardType::Creature) || chars.is(CardType::Land) { Fired::about(Target::Object(*permanent)) } else { None }
}

/// "put an hourglass counter on it" (CR 122.1): the permanent that became tapped, if it is still on the battlefield (CR 400.7).
fn hourglass_on_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(permanent) = item.subject {
        g.add_counters(permanent, CounterKind::Hourglass, 1);
    }
    Ok(())
}

/// "remove all hourglass counters from permanents that player controls" (CR 122.1): the player whose upkeep it is, the
/// counters on each permanent that player controls, whatever else it has.
fn clear_hourglasses(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(player) = item.subject else { return Ok(()) };
    for permanent in g.permanents_of(player) {
        g.remove_counters(permanent, CounterKind::Hourglass, i32::MAX);
    }
    Ok(())
}

/// "Each permanent with an hourglass counter on it doesn't untap during its controller's untap step" (CR 502.3): a ban on any
/// permanent that has one, whoever controls it (CR 113.1a: an effect of this card, not an ability of the permanent).
fn has_hourglass(q: &dyn Query, _: &Asker, id: ObjectId) -> bool {
    q.obj(id).counters(CounterKind::Hourglass) > 0
}

pub static CARD: CardDef = CardDef {
    untap_bans: &[has_hourglass],
    abilities: &[
        triggered(
            when(EventMask::TAPPED, creature_or_land_becomes_tapped),
            hourglass_on_it,
            "Whenever a creature or land becomes tapped, put an hourglass counter on it.",
        ),
        triggered(
            EACH_PLAYERS_UPKEEP,
            clear_hourglasses,
            "At the beginning of each player's upkeep, remove all hourglass counters from permanents that player controls.",
        ),
    ],
    ..oracle::TEMPORAL_DISTORTION
};
