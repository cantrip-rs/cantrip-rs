use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Whenever you put one or more counters on a permanent or player" (CR 122.6, 122.6a, 603.2c): counters of any kind put by this
/// ability's controller on a permanent (one entering with them included, a card in another zone being no permanent: the event's
/// `types` are those it had as they were put, CR 109.2) or on a player (poison, energy, experience, ...), anyone's. The subject
/// is the permanent or player, and `data[0]` the number put - added up over the kinds of one batch put on the same subject
/// (`.sums_per_subject()`), so counters put on two things at once are two triggers (CR 603.2c) and "that much" is what was put.
fn you_put_counters_on_a_permanent_or_player(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::CountersPut { object, amount, by, types, .. } if *by == me.controller && types.iter().next().is_some() => {
            Some(Fired { subject: Target::Object(*object), data: [*amount as u32, 0] })
        }
        Event::PlayerCountersPut { player, amount, by, .. } if *by == me.controller => {
            Some(Fired { subject: Target::Player(*player), data: [*amount, 0] })
        }
        _ => None,
    }
}

/// "Target opponent, creature an opponent controls, or planeswalker an opponent controls" (CR 115.1, 109.5).
fn opponent_or_their_creature_or_planeswalker(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::OPPONENT.filter)(q, asker, t) || (targets::CREATURE_OR_PLANESWALKER_AN_OPPONENT_CONTROLS.filter)(q, asker, t)
}

/// "This enchantment deals that much damage to target ..." (CR 120.3): the number of counters the trigger carries.
fn deal_that_much_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    cantrip_mechanics::damage_target(g, item, 0, item.data[0]);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask(EventMask::COUNTERS.0 | EventMask::PLAYER_COUNTERS.0), you_put_counters_on_a_permanent_or_player),
        deal_that_much_damage,
        "Whenever you put one or more counters on a permanent or player, this enchantment deals that much damage to target opponent, creature an opponent controls, or planeswalker an opponent controls.",
    )
    .sums_per_subject()
    .targets(&[target(opponent_or_their_creature_or_planeswalker)])],
    ..oracle::ALL_WILL_BE_ONE
};
