use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
        cost("{U}").and(TAP),
        effects::first_target_gains_flying,
        "{U}, {T}: Target creature gains flying until end of turn.",
    )
    .targets(&[targets::CREATURE]),
        ability(
        cost("{B}").and(TAP),
        effects::target_creature_gets::<-2, 0>,
        "{B}, {T}: Target creature gets -2/-0 until end of turn.",
    ).targets(&[targets::CREATURE]),
    ],
    ..oracle::ANA_DISCIPLE
};
