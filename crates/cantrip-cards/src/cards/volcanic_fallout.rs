use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "This spell can't be countered. Volcanic Fallout deals 2 damage to each creature and each player." (CR 101.2, 120.3): the damage
/// is dealt to all of them at once. That it can't be countered is the core keyword of its characteristics.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::damage_each_creature_and_player::<2>),
    ..oracle::VOLCANIC_FALLOUT
};
