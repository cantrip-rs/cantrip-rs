use cantrip_api::*;
use cantrip_mechanics::combat;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    block_requirements: &[combat::all_creatures_able_to_block_this_do_so],
    ..oracle::BREAKER_OF_ARMIES
};
