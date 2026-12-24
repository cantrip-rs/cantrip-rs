use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target opponent mills seven cards." (CR 701.17a): the target opponent's top seven cards go to the graveyard
/// (`effects::target_player_mills`).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::OPPONENT], effects::target_player_mills::<7>),
    ..oracle::MIND_SCULPT
};
