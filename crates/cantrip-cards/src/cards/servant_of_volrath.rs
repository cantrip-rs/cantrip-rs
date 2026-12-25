use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_LEAVES, effects::sacrifice_a_creature, "When this creature leaves the battlefield, sacrifice a creature.")],
    ..oracle::SERVANT_OF_VOLRATH
};
