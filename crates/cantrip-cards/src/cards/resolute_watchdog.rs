use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{1}, Sacrifice this creature: Target creature you control gains indestructible until end of turn." The Watchdog may
/// target itself; with its cost paid the target is illegal and nothing happens (the ruling, CR 608.2b).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}").and(SACRIFICE_THIS),
        effects::target_creature_gains_indestructible,
        "{1}, Sacrifice this creature: Target creature you control gains indestructible until end of turn.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL])],
    ..oracle::RESOLUTE_WATCHDOG
};
