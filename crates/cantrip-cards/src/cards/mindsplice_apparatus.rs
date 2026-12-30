use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, effects, triggers};
use cantrip_oracle as oracle;

/// "Instant and sorcery spells you cast cost {1} less to cast for each oil counter on this artifact" (CR 601.2f, 118.7a): the
/// counters it has as the spell's cost is determined, taken from the generic mana only.
fn instants_and_sorceries_cost_less_per_oil_counter(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    let oil = q.state().obj(source).counters(CounterKind::Oil).max(0) as u32;
    cost_reduction::instants_and_sorceries_you_cast_cost_less_by(q, source, player, costed, oil)
}

/// Flash is a core keyword.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        effects::counters_on_self::<{ CounterKind::Oil as usize }, 1>,
        "At the beginning of your upkeep, put an oil counter on this artifact.",
    )],
    cost_changes: &[instants_and_sorceries_cost_less_per_oil_counter],
    ..oracle::MINDSPLICE_APPARATUS
};
