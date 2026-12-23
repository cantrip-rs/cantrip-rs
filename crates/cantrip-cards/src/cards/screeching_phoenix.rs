use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{2}{R}: Creatures you control get +1/+0 until end of turn." (CR 611.2c)
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}{R}"), effects::creatures_you_control_get::<1, 0>, "{2}{R}: Creatures you control get +1/+0 until end of turn.")],
    ..oracle::SCREECHING_PHOENIX
};
