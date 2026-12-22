use cantrip_api::*;
use cantrip_mechanics::{effects, sunburst};
use cantrip_oracle as oracle;

/// "Remove two +1/+1 counters from this creature: It gets +4/+4 until end of turn." (CR 122.1, 611.2a): "it" is this creature.
pub static CARD: CardDef = CardDef {
    enters: Some(sunburst::enters),
    abilities: &[ability(
        remove_counters(CounterKind::PlusOne, 2),
        effects::this_gets::<4, 4>,
        "Remove two +1/+1 counters from this creature: It gets +4/+4 until end of turn.",
    )],
    ..oracle::SAWTOOTH_THRESHER
};
