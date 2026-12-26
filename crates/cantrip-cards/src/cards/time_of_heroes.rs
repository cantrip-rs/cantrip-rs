use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "Each creature you control with a level counter on it" (CR 613.1g): `your_creatures`, and at least one level counter on it.
/// Only the Layer PtModify +2/+2 is given here; a level symbol's own P/T (PtSet) applies before it.
fn your_creatures_with_level_counters(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    statics::your_creatures(q, source, affected, so_far) && q.state().obj(affected).counters(CounterKind::Level) > 0
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        your_creatures_with_level_counters,
        statics::plus_pt::<2, 2>,
        "Each creature you control with a level counter on it gets +2/+2.",
    )],
    ..oracle::TIME_OF_HEROES
};
