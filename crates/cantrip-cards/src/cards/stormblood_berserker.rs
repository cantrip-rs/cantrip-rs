use cantrip_api::*;
use cantrip_mechanics::bloodthirst::bloodthirst;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef { abilities: &[bloodthirst::<2>()], ..oracle::STORMBLOOD_BERSERKER };
