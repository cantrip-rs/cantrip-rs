use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "You gain 1 life for each land you control." (CR 119.3, 608.2c): the lands are counted as the spell resolves.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::gain_life_per_land_you_control::<1>),
    ..oracle::BOUNTIFUL_HARVEST
};
