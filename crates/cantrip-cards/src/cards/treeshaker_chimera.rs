use cantrip_api::*;
use cantrip_mechanics::{combat, effects, triggers::THIS_DIES};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    block_requirements: &[combat::all_creatures_able_to_block_this_do_so],
    // "When this creature dies, draw three cards." (CR 700.4, 603.10a)
    abilities: &[triggered(THIS_DIES, |g, item| effects::draw(g, item, 3), "When this creature dies, draw three cards.")],
    ..oracle::TREESHAKER_CHIMERA
};
