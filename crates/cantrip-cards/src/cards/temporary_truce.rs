use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::each_player_may_draw_up_to_two_then_gains_two_for_each_card_short),
    ..oracle::TEMPORARY_TRUCE
};
