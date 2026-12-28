use cantrip_api::*;
use cantrip_mechanics::{counters, targets};
use cantrip_oracle as oracle;

/// "Whenever you put one or more counters on a creature" (CR 122.6, 603.2c): counters of any kind, put by you on anyone's
/// creature, one entering with them included, a creature just after they were put (CR 603.10). Once for each creature,
/// however many kinds were put at once (`sums_per_subject`).
fn you_put_counters_on_a_creature(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::CountersPut { object, amount, by, types, .. } if *amount > 0 && *by == me.controller && types.has(CardType::Creature) => {
            Fired::about(Target::Object(*object))
        }
        _ => None,
    }
}

/// "Until end of turn, that creature can't be blocked by creatures your opponents control" (CR 509.1b, 611.2a): a rule about
/// that object, no ability it gains, so it does not unblock a creature already blocked (the ruling, CR 509.1h).
fn cant_be_blocked_by_your_opponents_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = item.subject.object() else { return Ok(()) };
    g.add_effect(item.object, creature, EffectKind::BlockRestriction { card: item.ability.card, index: 0 }, Duration::EndOfTurn);
    Ok(())
}

/// The restriction on the creature `on` as an attacker: "you" is the controller of the effect on it.
fn not_by_the_opponents_of_the_one_who_put(q: &dyn Query, on: ObjectId, blocker: ObjectId, attacker: ObjectId) -> bool {
    let this = q.card_id(&CARD);
    let state = q.state();
    on != attacker
        || !state.effects.iter().any(|e| {
            e.affected == on
                && matches!(e.kind, EffectKind::BlockRestriction { card, .. } if card == this)
                && state.opponents(e.controller).any(|o| o == q.controller(blocker))
        })
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::COUNTERS, you_put_counters_on_a_creature),
            cant_be_blocked_by_your_opponents_this_turn,
            "Whenever you put one or more counters on a creature, until end of turn, that creature can't be blocked by creatures your opponents control.",
        )
        .sums_per_subject(),
        ability(
            cost("{1}, {T}"),
            counters::move_a_counter_from_first_target_onto_second,
            "Steal \u{2014} {1}, {T}: Move a counter from target creature an opponent controls onto target creature you control. Activate only as a sorcery.",
        )
        .sorcery_speed()
        .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS, targets::CREATURE_YOU_CONTROL]),
    ],
    lasting_block_rules: &[LastingBlockRule { text: "Can't be blocked by creatures Rikku's controller's opponents control", allows: not_by_the_opponents_of_the_one_who_put }],
    ..oracle::RIKKU_RESOURCEFUL_GUARDIAN
};
