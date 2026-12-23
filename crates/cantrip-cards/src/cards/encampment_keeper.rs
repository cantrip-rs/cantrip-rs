use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{7}{W}, {T}, Sacrifice this creature: Creatures you control get +2/+2 until end of turn." (CR 611.2c, 701.21a)
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{7}{W}, {T}").and(SACRIFICE_THIS),
        effects::creatures_you_control_get::<2, 2>,
        "{7}{W}, {T}, Sacrifice this creature: Creatures you control get +2/+2 until end of turn.",
    )],
    ..oracle::ENCAMPMENT_KEEPER
};
