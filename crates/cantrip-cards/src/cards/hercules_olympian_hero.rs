use cantrip_api::*;
use cantrip_mechanics::{effects, history, triggers};
use cantrip_oracle as oracle;

/// "Whenever Hercules attacks, put a +1/+1 counter on him. He gains indestructible until end of turn." (CR 122.1, 702.12b): the
/// counter first, then the indestructibility until the end of the turn, both on the same object.
fn plus_one_counter_and_indestructible(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::plus_one_counter_on_this(g, item)?;
    g.end_sentence();
    effects::this_gains_indestructible(g, item)
}

/// "Whenever Hercules is dealt damage for the first time each turn" (CR 120.3, 603.2c): damage dealt to him with none dealt to him
/// earlier this turn. All the damage dealt to him at once is the one first time, whatever dealt it, and is added up
/// (`when_dealt_damage`).
fn first_damage_to_this_each_turn(q: &dyn Query, me: &Asker, damage: &DamageDealt) -> bool {
    damage.target == Target::Object(me.source) && !history::was_dealt_damage_this_turn(q.history(), me.source)
}

/// "Put that many +1/+1 counters on him" (CR 122.1): the damage the trigger matched, as Hungering Hydra reads it. A Hercules that
/// died from the damage is another object and gets none (CR 400.7), so he must survive it to get the counters.
fn that_many_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_counters(item.object, CounterKind::PlusOne, item.matched_damage_amount() as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ATTACKS,
            plus_one_counter_and_indestructible,
            "Whenever Hercules attacks, put a +1/+1 counter on him. He gains indestructible until end of turn.",
        ),
        triggered(
            when_dealt_damage(first_damage_to_this_each_turn),
            that_many_counters,
            "Whenever Hercules is dealt damage for the first time each turn, put that many +1/+1 counters on him.",
        )
        .damage_amount(),
    ],
    ..oracle::HERCULES_OLYMPIAN_HERO
};
