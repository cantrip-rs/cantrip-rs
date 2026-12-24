use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "This creature can't attack unless it has five or more +1/+1 counters on it" (CR 508.1c): asked of this creature as attackers are
/// declared, the counters it has then.
fn attacks_only_with_five_counters(q: &dyn Query, asker: &Asker, attacker: ObjectId, _: Target) -> bool {
    asker.source != attacker || q.obj(attacker).counters(CounterKind::PlusOne) >= 5
}

/// "This creature can't block unless it has five or more +1/+1 counters on it" (CR 509.1b): asked of this creature as blockers are
/// declared, the counters it has then.
fn blocks_only_with_five_counters(q: &dyn Query, source: ObjectId, blocker: ObjectId, _: ObjectId) -> bool {
    blocker != source || q.obj(source).counters(CounterKind::PlusOne) >= 5
}

pub static CARD: CardDef = CardDef {
    attack_rules: &[attacks_only_with_five_counters],
    block_rules: &[blocks_only_with_five_counters],
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, triggers::creature_attacks_you_or_a_planeswalker_you_control),
        effects::plus_one_counter_on_this,
        "Whenever a creature attacks you or a planeswalker you control, put a +1/+1 counter on this creature.",
    )],
    ..oracle::SLUMBERING_DRAGON
};
