use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::A_PLAYER_CYCLES_A_CARD, effects::this_gets::<2, 2>, "Whenever a player cycles a card, this creature gets +2/+2 until end of turn.")],
    ..oracle::STOIC_CHAMPION
};
