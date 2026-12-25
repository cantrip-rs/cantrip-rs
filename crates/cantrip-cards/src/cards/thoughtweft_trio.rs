use cantrip_api::*;
use cantrip_mechanics::{champion, combat};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[champion::A_KITHKIN, champion::WHEN_THIS_LEAVES],
    block_capacities: &[combat::can_block_any_number],
    ..oracle::THOUGHTWEFT_TRIO
};
