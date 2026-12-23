use cantrip_api::*;
use cantrip_mechanics::{afterlife, effects, tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            effects::that_player_discards_a_card,
            "Whenever this creature deals combat damage to a player, that player discards a card.",
        ),
        afterlife::trigger::<2>("Afterlife 2 (When this creature dies, create two 1/1 white and black Spirit creature tokens with flying.)"),
    ],
    ..oracle::ORZHOV_RACKETEERS
};

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_BLACK_FLYING_SPIRIT];
