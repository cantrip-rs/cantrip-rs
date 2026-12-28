use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "You gain 2 life for each creature you control." (CR 119.3, 608.2c): the creatures are counted as the spell resolves, and
/// creatures your opponents control are not counted.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::gain_life_per_creature_you_control::<2>),
    ..oracle::FESTIVAL_OF_TROKIN
};
