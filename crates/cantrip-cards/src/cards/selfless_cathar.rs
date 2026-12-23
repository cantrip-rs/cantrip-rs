use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{1}{W}, Sacrifice this creature: Creatures you control get +1/+1 until end of turn." (CR 611.2c, 701.21a)
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{W}").and(SACRIFICE_THIS),
        effects::creatures_you_control_get::<1, 1>,
        "{1}{W}, Sacrifice this creature: Creatures you control get +1/+1 until end of turn.",
    )],
    ..oracle::SELFLESS_CATHAR
};
