use cantrip_api::*;
use cantrip_mechanics::{spore, tokens};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &["Defender"],
    abilities: &[spore::UPKEEP, spore::SAPROLING],
    ..oracle::THALLID_SHELL_DWELLER
};

pub static EXTRA: &[&CardDef] = &[&tokens::SAPROLING];
