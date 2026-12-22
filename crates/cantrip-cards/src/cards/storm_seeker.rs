use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], effects::damage_target_player_for_cards_in_hand),
    ..oracle::STORM_SEEKER
};
