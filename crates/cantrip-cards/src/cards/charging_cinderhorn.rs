use cantrip_api::*;
use cantrip_mechanics::{history, triggers};
use cantrip_oracle as oracle;

/// "If no creatures attacked this turn" (CR 508.1, 603.4): only the active player's creatures are declared as attackers.
fn no_creatures_attacked_this_turn(q: &dyn Query, _: &Asker) -> bool {
    history::creatures_attacked_with(q, q.state().turn.active) == 0
}

/// "Put a fury counter on this creature. Then this creature deals damage equal to the number of fury counters on it to that player." (CR
/// 122.1, 120.3): the counters are read after the new one is on. If Charging Cinderhorn has left the battlefield it gets none and deals
/// the damage for the counters it last had there (CR 113.7a, 608.2h).
fn stoke_then_burn_that_player(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(player) = item.subject else { return Ok(()) };
    g.add_counters(item.object, CounterKind::Fury, 1);
    g.end_sentence();
    let counters = g.obj(item.object).counters(CounterKind::Fury).max(0) as u32;
    g.damage(item.object, Target::Player(player), counters);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_PLAYERS_END_STEP,
        stoke_then_burn_that_player,
        "At the beginning of each player's end step, if no creatures attacked this turn, put a fury counter on this creature. Then this creature deals damage equal to the number of fury counters on it to that player.",
    )
    .condition(no_creatures_attacked_this_turn)],
    ..oracle::CHARGING_CINDERHORN
};
