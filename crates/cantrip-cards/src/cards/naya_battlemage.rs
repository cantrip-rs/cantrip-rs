use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
        cost("{R}").and(TAP),
        effects::target_creature_gets::<2, 0>,
        "{R}, {T}: Target creature gets +2/+0 until end of turn.",
    ).targets(&[targets::CREATURE]),
        ability(cost("{W}").and(TAP), effects::tap_targets, "{W}, {T}: Tap target creature.").targets(&[targets::CREATURE]),
    ],
    ..oracle::NAYA_BATTLEMAGE
};
