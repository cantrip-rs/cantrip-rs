use cantrip_api::*;
use cantrip_mechanics::{goad, targets, triggers};
use cantrip_oracle as oracle;

/// "Put a shield counter on target creature an opponent controls" (CR 122.1c). The target is the one chosen; if it has
/// become illegal, nothing happens (CR 608.2b).
fn shield_target_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_counters(creature, CounterKind::Shield, 1);
    Ok(())
}

/// "Whenever you put one or more counters on a creature you don't control" (CR 122.6, 603.2): each placement of counters
/// by this card's controller on a creature on the battlefield that another player controls, of any kind. The trigger is
/// about that creature. Counters of several kinds put on it at once are one trigger for it, and counters put on several creatures at
/// once one for each (CR 603.2c): the batch is split by the creature.
fn you_put_counters_on_a_creature_you_dont_control(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::CountersPut { object, amount, by, types, .. }
            if *amount > 0
                && *by == me.controller
                && types.has(CardType::Creature)
                && q.is_on_battlefield(*object)
                && q.controller(*object) != me.controller =>
        {
            Some(Fired { subject: Target::Object(*object), data: [0, object.0] })
        }
        _ => None,
    }
}

/// "Tap that creature and goad it. It gains trample until your next turn." The creature is the one the trigger is about
/// (`item.subject`). The goad (CR 701.15b) and the trample both last until the next turn of this card's controller. The
/// tap and the goad are one sentence, the trample the next, so the changes are grouped one sentence at a time.
fn tap_and_goad_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    instruction(g, |g| {
        g.tap(creature);
        goad::goad(g, item, creature);
    });
    g.end_sentence();
    instruction(g, |g| {
        g.add_effect(
            item.object,
            creature,
            EffectKind::AddKeywords(Keywords::of(&[Keyword::Trample])),
            Duration::UntilNextTurnOf(item.controller),
        );
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            shield_target_creature,
            "At the beginning of your upkeep, put a shield counter on target creature an opponent controls.",
        )
        .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS]),
        triggered(
            when_asked(EventMask::COUNTERS, you_put_counters_on_a_creature_you_dont_control),
            tap_and_goad_it,
            "Whenever you put one or more counters on a creature you don't control, tap that creature and goad it. It gains trample until your next turn. (Until your next turn, that creature attacks each combat if able and attacks a player other than you if able.)",
        )
        .once_per_batch()
        .batch_by_data(),
    ],
    ..oracle::KROS_DEFENSE_CONTRACTOR
};
