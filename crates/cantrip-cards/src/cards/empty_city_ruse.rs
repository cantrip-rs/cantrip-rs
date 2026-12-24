use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::OPPONENT], effects::target_player_skips_combat_phases_of_next_turn),
    ..oracle::EMPTY_CITY_RUSE
};
