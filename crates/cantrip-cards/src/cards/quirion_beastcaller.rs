use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::{CREATURE_SPELL_YOU_CAST, THIS_DIES};
use cantrip_oracle as oracle;

/// "X is the number of +1/+1 counters on this creature" (CR 608.2h, 601.2d): the division's total, read from the +1/+1 counters the
/// creature had as it last was on the battlefield (CR 603.10a), fixed as the trigger goes on the stack.
fn plus_one_counters_on_this_creature(q: &dyn Query, asker: &Asker, _x: u32) -> u32 {
    q.obj(asker.source).counters(CounterKind::PlusOne) as u32
}

/// Quirion Beastcaller: "Whenever you cast a creature spell, put a +1/+1 counter on this creature" (CR 603.1), and "When this creature
/// dies, distribute X +1/+1 counters among any number of target creatures you control, where X is the number of +1/+1 counters on
/// this creature" (CR 603.10a). Each target gets at least one (CR 601.2d).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            CREATURE_SPELL_YOU_CAST,
            effects::plus_one_counter_on_this,
            "Whenever you cast a creature spell, put a +1/+1 counter on this creature.",
        ),
        triggered(
            THIS_DIES,
            effects::distribute_plus_one_counters,
            "When this creature dies, distribute X +1/+1 counters among any number of target creatures you control, where X is the number of +1/+1 counters on this creature.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL.between(0, TargetSpec::ANY_NUMBER)])
        .divide(Divide { total: TargetSpec::COUNTED, reads: Some(plus_one_counters_on_this_creature) }),
    ],
    ..oracle::QUIRION_BEASTCALLER
};
