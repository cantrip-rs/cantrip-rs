use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{1}"),
            effects::this_gets::<1, -1>,
            "{1}: This creature gets +1/-1 until end of turn.",
        ),
        triggered(
        triggers::THIS_DIES,
        effects::damage_first_target::<3>,
        "When this creature dies, it deals 3 damage to any target.",
    )
    .targets(&[targets::ANY]),
    ],
    ..oracle::STORM_GODS_ORACLE
};
