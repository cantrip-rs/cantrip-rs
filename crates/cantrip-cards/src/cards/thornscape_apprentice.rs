use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
        cost("{R}").and(TAP),
        effects::first_target_gains_first_strike,
        "{R}, {T}: Target creature gains first strike until end of turn.",
    ).targets(&[targets::CREATURE]),
        ability(cost("{W}").and(TAP), effects::tap_targets, "{W}, {T}: Tap target creature.").targets(&[targets::CREATURE]),
    ],
    ..oracle::THORNSCAPE_APPRENTICE
};
