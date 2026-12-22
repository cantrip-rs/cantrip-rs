use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Creatures you control get +2/+0 until end of turn." (CR 611.2a, 611.2c, 514.2).
pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::creatures_you_control_get::<2, 0>),
    ..oracle::PATH_OF_ANGERS_FLAME
};
