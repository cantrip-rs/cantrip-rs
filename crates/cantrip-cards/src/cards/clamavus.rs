use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "Each creature you control gets +1/+1 for each +1/+1 counter on it" (CR 613.4c, 122.1): read in layer 7c for each affected creature,
/// by its own counters, not the Clamavus's. A creature with none is unchanged.
fn plus_one_for_each_plus_one_counter_on_it(q: &dyn LayerQuery, _source: ObjectId, affected: ObjectId, chars: &mut Chars) {
    let n = q.state().obj(affected).counters(CounterKind::PlusOne).max(0);
    chars.power = chars.power.map(|v| v + n);
    chars.toughness = chars.toughness.map(|v| v + n);
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability_for_each(
        Layer::PtModify,
        statics::your_creatures,
        plus_one_for_each_plus_one_counter_on_it,
        "Proclamator Hailer \u{2014} Each creature you control gets +1/+1 for each +1/+1 counter on it.",
    )],
    ..oracle::CLAMAVUS
};
