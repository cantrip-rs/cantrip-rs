use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Creatures you control get +2/+1 until end of turn." (CR 611.2c): the creatures there as it resolves.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::creatures_you_control_get::<2, 1>),
    rebound: true,
    ..oracle::GREAT_TEACHERS_DECREE
};
