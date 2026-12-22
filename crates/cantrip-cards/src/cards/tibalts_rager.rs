use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
        triggers::THIS_DIES,
        effects::damage_first_target::<1>,
        "When this creature dies, it deals 1 damage to any target.",
    )
    .targets(&[targets::ANY]),
        ability(cost("{1}{R}"), effects::this_gets::<2, 0>, "{1}{R}: This creature gets +2/+0 until end of turn."),
    ],
    ..oracle::TIBALTS_RAGER
};
