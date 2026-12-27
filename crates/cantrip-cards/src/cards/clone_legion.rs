use cantrip_api::*;
use cantrip_mechanics::{copy, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], |g, item| copy::copy_each_creature_target_player_controls(g, item, |values| values)),
    ..oracle::CLONE_LEGION
};
