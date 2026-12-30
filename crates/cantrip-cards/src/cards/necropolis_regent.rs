use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Whenever a creature you control deals combat damage to a player" (CR 510.2, 603.2): the creature that dealt the damage is
/// the trigger's subject, so "it" in "put that many +1/+1 counters on it" is that creature, and the damage it dealt is carried
/// in `data[0]` for `.damage_amount()`. One trigger for each creature and player, as the damage is dealt together.
fn creature_you_control_deals_combat_damage_to_a_player(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source: from, target: Target::Player(_), amount, kind, .. }
            if kind.is_combat() && *amount > 0 && q.controller(*from) == me.controller && q.chars(*from).is(CardType::Creature) =>
        {
            Some(Fired { subject: Target::Object(*from), data: [*amount, 0] })
        }
        _ => None,
    }
}

/// "Put that many +1/+1 counters on it" (CR 122.1, 400.7): the number of counters is the damage the trigger matched, and the
/// creature is the trigger's subject. A creature that has left the battlefield by now is a new object and gets none.
fn put_that_many_counters_on_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = item.subject.object().filter(|&c| targets::permanent(g, c)) {
        g.add_counters(creature, CounterKind::PlusOne, item.matched_damage_amount() as i32);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, creature_you_control_deals_combat_damage_to_a_player),
        put_that_many_counters_on_it,
        "Whenever a creature you control deals combat damage to a player, put that many +1/+1 counters on it.",
    )
    .damage_amount()],
    ..oracle::NECROPOLIS_REGENT
};
