use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef { abilities: &[effects::SACRIFICE_THIS_ENCHANTMENT_TO_RETURN_A_CREATURE], ..oracle::SEAL_OF_REMOVAL };
