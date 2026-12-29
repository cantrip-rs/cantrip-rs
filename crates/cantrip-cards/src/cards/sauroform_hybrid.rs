use cantrip_api::*;
use cantrip_mechanics::adapt;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{4}{G}{G}"), adapt::adapt_this::<4>, "{4}{G}{G}: Adapt 4.")],
    ..oracle::SAUROFORM_HYBRID
};
