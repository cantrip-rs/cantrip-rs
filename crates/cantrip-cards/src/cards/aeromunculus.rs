use cantrip_api::*;
use cantrip_mechanics::adapt;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}{G}{U}"), adapt::adapt_this::<1>, "{2}{G}{U}: Adapt 1.")],
    ..oracle::AEROMUNCULUS
};
