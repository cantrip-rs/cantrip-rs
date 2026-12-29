use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Creatures your opponents control with -1/-1 counters on them can't block." (CR 509.1b): the opponents of this creature's
/// controller, and a counter of that kind alone.
fn they_cant_block(q: &dyn Query, source: ObjectId, blocker: ObjectId, _: ObjectId) -> bool {
    !(q.state().opponents(q.controller(source)).any(|p| p == q.controller(blocker)) && q.obj(blocker).counters(CounterKind::MinusOne) > 0)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS_OR_ATTACKS,
        effects::minus_one_counters_on_target::<1>,
        "Whenever this creature enters or attacks, put a -1/-1 counter on up to one target creature.",
    )
    .targets(&[targets::CREATURE.optional()])],
    block_rules: &[they_cant_block],
    ..oracle::SPITTING_DILOPHOSAURUS
};
