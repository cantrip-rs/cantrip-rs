use cantrip_api::*;
use cantrip_mechanics::{domain::target_creature_gets_per_type, targets};
use cantrip_oracle as oracle;

/// "Domain \u{2014} {3}, {T}: Target creature gets +1/+1 until end of turn for each basic land type among lands you control." (CR 602.1, 611.2a, 305.6).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}").and(TAP),
        target_creature_gets_per_type::<1, 1>,
        "Domain \u{2014} {3}, {T}: Target creature gets +1/+1 until end of turn for each basic land type among lands you control.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::POWER_ARMOR
};
