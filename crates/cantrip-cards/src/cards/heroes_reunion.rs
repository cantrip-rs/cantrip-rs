use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target player gains 7 life" (CR 119.3, 608.2b): the first targeted player gains the life if still legal.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], effects::target_player_gains::<7>),
    ..oracle::HEROES_REUNION
};
