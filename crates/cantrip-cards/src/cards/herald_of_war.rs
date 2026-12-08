use cantrip_api::*;
use cantrip_mechanics::effects::plus_one_counter_on_this;
use cantrip_mechanics::triggers::THIS_ATTACKS;
use cantrip_mechanics::{cost_reduction, lands};
use cantrip_oracle as oracle;

/// "Angel spells and Human spells you cast cost {1} less to cast for each +1/+1 counter on this creature" (CR 601.2f, 118.7a): the
/// counters counted as the cost is determined; a spell that is both an Angel and a Human costs that much less once (ruling 2012-05-01).
fn angel_and_human_spells_cost_less_per_counter(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    let counters = q.obj(source).counters(CounterKind::PlusOne).max(0) as u32;
    cost_reduction::either_subtype_spells_you_cast_by(q, source, player, costed, lands::sub(Subtype::Angel), lands::sub(Subtype::Human), counters)
}

pub static CARD: CardDef = CardDef {
    cost_changes: &[angel_and_human_spells_cost_less_per_counter],
    abilities: &[triggered(THIS_ATTACKS, plus_one_counter_on_this, "Whenever this creature attacks, put a +1/+1 counter on it.")],
    ..oracle::HERALD_OF_WAR
};
