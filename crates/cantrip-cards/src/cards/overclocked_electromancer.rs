use cantrip_api::*;
use cantrip_mechanics::{double, energy, triggers};
use cantrip_oracle as oracle;

/// The excess damage `creature` was dealt this turn (CR 120.10). Damage dealt together stands together in the history, and each of its
/// records carries the excess all its sources dealt, so one event counts once however many sources it had. A new event is told by a
/// different excess, a source seen again, or another kind of event between them: each resolution and each step leaves one.
fn excess_damage_this_turn(q: &dyn Query, creature: ObjectId) -> u32 {
    let mut total = 0;
    let mut dealt_together = 0;
    let mut sources: Vec<ObjectId> = Vec::new();
    for record in q.history().this_turn() {
        let Some(dealt) = DamageDealt::of(&record.event) else {
            sources.clear();
            continue;
        };
        if dealt.target != Target::Object(creature) {
            continue;
        }
        if sources.is_empty() || dealt_together != dealt.recipient_excess || sources.contains(&dealt.source) {
            dealt_together = dealt.recipient_excess;
            total += dealt.recipient_excess;
            sources.clear();
        }
        sources.push(dealt.source);
    }
    total
}

/// "Whenever this creature deals combat damage to a creature, if that creature was dealt excess damage this turn" (CR 603.2, 603.4): by any
/// source, this damage included, which is not in the history while its triggers are looked for. The creature is the subject.
fn combat_damages_a_creature_dealt_excess_damage(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source, target: Target::Object(creature), kind, recipient_excess, .. }
            if *source == me.source
                && kind.is_combat()
                && kind.dealt_to_creature()
                && (*recipient_excess > 0 || excess_damage_this_turn(q, *creature) > 0) =>
        {
            Fired::about(Target::Object(*creature))
        }
        _ => None,
    }
}

/// "You get X {E}, where X is that excess damage." (CR 107.14, 608.2h): with none the condition fails, and nothing is gotten.
fn energy_for_that_excess_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(creature) = item.subject {
        let excess = excess_damage_this_turn(&*g, creature);
        g.change_energy(item.controller, excess as i32);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::BEGINNING_OF_YOUR_COMBAT,
            energy::may_pay_energy_put_plus_one_counter_on_this::<3>,
            "At the beginning of combat on your turn, you may pay {E}{E}{E}. If you do, put a +1/+1 counter on this creature.",
        ),
        triggered(
            triggers::THIS_ATTACKS,
            |g, item| {
                double::power(g, item.object, item.object);
                Ok(())
            },
            "Whenever this creature attacks, double its power until end of turn.",
        ),
        triggered(
            when_asked(EventMask::DAMAGE, combat_damages_a_creature_dealt_excess_damage),
            energy_for_that_excess_damage,
            "Whenever this creature deals combat damage to a creature, if that creature was dealt excess damage this turn, you get X {E}, where X is that excess damage.",
        ),
    ],
    ..oracle::OVERCLOCKED_ELECTROMANCER
};
