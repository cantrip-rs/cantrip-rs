use cantrip_api::*;
use cantrip_mechanics::{effects, sunburst, targets};
use cantrip_oracle as oracle;

/// "Flash" (CR 702.8): this artifact may be cast any time its controller could cast an instant.
/// "Remove a charge counter from this artifact: Target creature gets +1/+1 until end of turn." (CR 602.2, 122.1, 611.2a).
pub static CARD: CardDef = CardDef {
    enters: Some(sunburst::enters),
    abilities: &[ability(
        remove_counters(CounterKind::Charge, 1),
        effects::target_creature_gets::<1, 1>,
        "Remove a charge counter from this artifact: Target creature gets +1/+1 until end of turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::BATON_OF_COURAGE
};
