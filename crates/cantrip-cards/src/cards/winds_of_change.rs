use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::each_player_shuffles_hand_into_library_then_draws),
    ..oracle::WINDS_OF_CHANGE
};
