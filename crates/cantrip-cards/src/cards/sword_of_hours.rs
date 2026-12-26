use cantrip_api::*;
use cantrip_mechanics::{attach::equip, double, triggers::ATTACHED_CREATURE_ATTACKS_SUBJECT};
use cantrip_oracle as oracle;

/// The creature the ability is about, while it is still on the battlefield as the object it was (CR 400.7).
fn that_creature(g: &dyn Game, item: &StackItem) -> Option<ObjectId> {
    item.subject.object().filter(|&creature| g.is_on_battlefield(creature))
}

fn put_a_counter_on_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = that_creature(g, item) {
        g.add_counters(creature, CounterKind::PlusOne, 1);
    }
    Ok(())
}

/// "Whenever equipped creature deals combat damage" (CR 120.2a, 510.2), to anything: once for all it deals at one time.
/// The creature is the subject, "that creature".
fn equipped_creature_deals_combat_damage(q: &dyn Query, sword: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source, kind, amount, .. } if kind.is_combat() && *amount > 0 && q.attached_to(sword) == Some(*source) => Fired::about(Target::Object(*source)),
        _ => None,
    }
}

/// "Roll a d12. If the result is greater than the damage dealt or the result is 12, double the number of +1/+1 counters on that
/// creature." (CR 706.2, 701.10e): the die is rolled even if the creature has left.
fn roll_to_double(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let result = g.roll_die(item.controller, 12).result;
    let greater = i64::from(result) > i64::from(item.matched_damage_amount());
    if (greater || result == 12)
        && let Some(creature) = that_creature(g, item)
    {
        double::counters(g, &[creature], CounterKind::PlusOne);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(ATTACHED_CREATURE_ATTACKS_SUBJECT, put_a_counter_on_it, "Whenever equipped creature attacks, put a +1/+1 counter on it."),
        triggered(
            when(EventMask::DAMAGE, equipped_creature_deals_combat_damage),
            roll_to_double,
            "Whenever equipped creature deals combat damage, roll a d12. If the result is greater than the damage dealt or the result is 12, double the number of +1/+1 counters on that creature.",
        )
        .sums_per_subject()
        .damage_amount(),
        equip(mana("{2}"), "Equip {2}"),
    ],
    ..oracle::SWORD_OF_HOURS
};
