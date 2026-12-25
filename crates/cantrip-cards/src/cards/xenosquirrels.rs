use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_plus_one_counters::<2>),
    // "After you roll a die, you may remove a +1/+1 counter from this creature. If you do, increase or decrease the result by 1."
    // (CR 706.2a)
    roll_modifiers: &[RollModifier {
        applies: |g, me, player| player == me.controller && g.obj(me.source).counters(CounterKind::PlusOne) > 0,
        pay: |g, me| Ok(g.remove_counters(me.source, CounterKind::PlusOne, 1) == 1),
        cost: "Remove a +1/+1 counter",
        once_each_turn: false,
    }],
    ..oracle::XENOSQUIRRELS
};
