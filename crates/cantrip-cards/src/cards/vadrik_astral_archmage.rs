use cantrip_api::*;
use cantrip_mechanics::triggers::DAY_BECOMES_NIGHT_OR_NIGHT_BECOMES_DAY;
use cantrip_mechanics::{cost_reduction, day_night, effects};
use cantrip_oracle as oracle;

/// "Instant and sorcery spells you cast cost {X} less to cast, where X is Vadrik's power." (CR 601.2f, 118.7a): a generic
/// reduction, X the power Vadrik has as the cost is determined, a negative one reducing nothing (CR 107.1b). The cost is
/// locked in before mana abilities are activated, so his power changing then alters nothing (the card's ruling).
fn instants_and_sorceries_cost_vadriks_power_less(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    let power = q.chars(source).power.unwrap_or(0);
    cost_reduction::instants_and_sorceries_you_cast_cost_less_by(q, source, player, costed, power.max(0) as u32)
}

pub static CARD: CardDef = CardDef {
    enters: Some(day_night::becomes_day_as_enters),
    cost_changes: &[instants_and_sorceries_cost_vadriks_power_less],
    abilities: &[triggered(
        DAY_BECOMES_NIGHT_OR_NIGHT_BECOMES_DAY,
        effects::plus_one_counter_on_this,
        "Whenever day becomes night or night becomes day, put a +1/+1 counter on Vadrik.",
    )],
    ..oracle::VADRIK_ASTRAL_ARCHMAGE
};
