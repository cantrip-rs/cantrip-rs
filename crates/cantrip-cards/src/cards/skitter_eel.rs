use cantrip_api::*;
use cantrip_mechanics::adapt;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}{U}"), adapt::adapt_this::<2>, "{2}{U}: Adapt 2.")],
    ..oracle::SKITTER_EEL
};
