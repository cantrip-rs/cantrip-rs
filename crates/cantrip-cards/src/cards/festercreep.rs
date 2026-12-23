use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_plus_one_counters::<1>),
    abilities: &[ability(
        cost("{1}{B}").and(remove_counters(CounterKind::PlusOne, 1)),
        effects::other_creatures_get::<-1, -1>,
        "{1}{B}, Remove a +1/+1 counter from this creature: All other creatures get -1/-1 until end of turn.",
    )],
    ..oracle::FESTERCREEP
};
