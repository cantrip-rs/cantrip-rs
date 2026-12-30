use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{B}").and(life(1)),
        effects::this_gets::<1, 1>,
        "{B}, Pay 1 life: This creature gets +1/+1 until end of turn.",
    )],
    ..oracle::GRIMCLAW_BATS
};
