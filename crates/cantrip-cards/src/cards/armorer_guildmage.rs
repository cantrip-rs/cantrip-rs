use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
        cost("{B}").and(TAP),
        effects::target_creature_gets::<1, 0>,
        "{B}, {T}: Target creature gets +1/+0 until end of turn.",
    ).targets(&[targets::CREATURE]),
        ability(
        cost("{G}").and(TAP),
        effects::target_creature_gets::<0, 1>,
        "{G}, {T}: Target creature gets +0/+1 until end of turn.",
    ).targets(&[targets::CREATURE]),
    ],
    ..oracle::ARMORER_GUILDMAGE
};
