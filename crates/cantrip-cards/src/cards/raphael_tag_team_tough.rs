use cantrip_api::*;
use cantrip_mechanics::effects::untap_attackers_and_add_a_combat_phase;
use cantrip_oracle as oracle;

/// "Whenever Raphael deals combat damage to a player for the first time each turn" (CR 510.2, 603.2): its own combat damage to a
/// player, and no such damage of its own earlier this turn. Damage of zero is no damage event at all, so none needs checking for.
/// The history ends just before the events of the time being judged, so several at once find none before them and are the one
/// first time (CR 603.2c).
fn deals_combat_damage_to_a_player_for_the_first_time_each_turn(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source, target: Target::Player(_), kind, .. } if *source == me.source && kind.is_combat() => {
            let dealt_before = q.history().this_turn().iter().any(|r| {
                matches!(r.event, Event::Damage { source: from, target: Target::Player(_), kind: k, .. }
                    if from == me.source && k.is_combat())
            });
            if dealt_before { None } else { Fired::PLAIN }
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, deals_combat_damage_to_a_player_for_the_first_time_each_turn).for_the_first_time(),
        untap_attackers_and_add_a_combat_phase,
        "Whenever Raphael deals combat damage to a player for the first time each turn, untap all attacking creatures. After this combat phase, there is an additional combat phase.",
    )],
    ..oracle::RAPHAEL_TAG_TEAM_TOUGH
};
