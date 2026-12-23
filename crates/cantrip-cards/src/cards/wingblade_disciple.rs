use cantrip_api::*;
use cantrip_mechanics::{flurry, tokens};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[flurry::trigger("Flurry \u{2014} Whenever you cast your second spell each turn, create a 1/1 white Bird creature token with flying.", tokens::create_birds::<1>)],
    ..oracle::WINGBLADE_DISCIPLE
};

pub static EXTRA: &[&CardDef] = &[&tokens::BIRD];
