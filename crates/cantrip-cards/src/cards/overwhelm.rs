use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Creatures you control get +3/+3 until end of turn." (CR 611.2a, 611.2c, 514.2). Convoke is the content JSON's `"convoke": true`.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::creatures_you_control_get::<3, 3>),
    ..oracle::OVERWHELM
};
