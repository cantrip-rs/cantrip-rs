use cantrip_api::*;
use cantrip_mechanics::{combat, effects};
use cantrip_oracle as oracle;

pub static BACK: CardDef = CardDef {
    must_be_blocked: &[combat::this_must_be_blocked_if_able],
    block_capacities: &[combat::can_block_an_additional_creature],
    ..oracle::FIBROUS_ENTANGLER
};

pub static CARD: CardDef = CardDef {
    block_capacities: &[combat::can_block_an_additional_creature],
    abilities: &[ability(cost("{6}{G}"), effects::transform_self, "{6}{G}: Transform this creature.")],
    back: Some(&BACK),
    ..oracle::TANGLECLAW_WEREWOLF
};
