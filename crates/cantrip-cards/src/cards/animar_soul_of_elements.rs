use cantrip_api::*;
use cantrip_mechanics::effects::plus_one_counter_on_this;
use cantrip_mechanics::triggers::CREATURE_SPELL_YOU_CAST;
use cantrip_mechanics::{cost_reduction, protection};
use cantrip_oracle as oracle;

/// "Creature spells you cast cost {1} less to cast for each +1/+1 counter on Animar" (CR 601.2f, 118.7a): the counters
/// counted as the cost is determined, so the counter a spell's own cast trigger adds does not reduce that spell (ruling
/// 2018-03-16: the trigger resolves after the cost is paid).
fn creature_spells_cost_less_per_counter(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    let counters = q.obj(source).counters(CounterKind::PlusOne).max(0) as u32;
    cost_reduction::spells_you_cast(q, source, player, costed, CardType::Creature, counters)
}

pub static CARD: CardDef = CardDef {
    statics: &[
        protection::from::<{ Color::White as u8 }>("Protection from white"),
        protection::from::<{ Color::Black as u8 }>("Protection from black"),
    ],
    cost_changes: &[creature_spells_cost_less_per_counter],
    abilities: &[triggered(CREATURE_SPELL_YOU_CAST, plus_one_counter_on_this, "Whenever you cast a creature spell, put a +1/+1 counter on Animar.")],
    ..oracle::ANIMAR_SOUL_OF_ELEMENTS
};
