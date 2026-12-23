use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{8}: Creatures you control get +3/+0 until end of turn."
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{8}"), effects::creatures_you_control_get::<3, 0>, "{8}: Creatures you control get +3/+0 until end of turn.")],
    ..oracle::LAVAFUME_INVOKER
};
