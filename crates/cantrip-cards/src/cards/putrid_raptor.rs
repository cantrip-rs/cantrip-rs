use cantrip_api::*;
use cantrip_mechanics::{morph, targets::filters};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef { ways: &[morph::way(discard(1, filters::zombie), "Morph\u{2014}Discard a Zombie card.")], ..oracle::PUTRID_RAPTOR };
