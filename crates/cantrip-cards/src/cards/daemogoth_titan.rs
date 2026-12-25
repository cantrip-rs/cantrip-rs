use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::THIS_ATTACKS_OR_BLOCKS;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ATTACKS_OR_BLOCKS, effects::sacrifice_a_creature, "Whenever this creature attacks or blocks, sacrifice a creature.")],
    ..oracle::DAEMOGOTH_TITAN
};
