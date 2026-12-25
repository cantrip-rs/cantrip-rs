use cantrip_api::*;
use cantrip_mechanics::{bloodthirst::bloodthirst, flanking};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef { abilities: &[bloodthirst::<1>(), flanking::TRIGGER], ..oracle::BOGARDAN_LANCER };
