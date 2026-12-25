use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::UNBLOCKED, triggers::this_attacks_and_isnt_blocked),
        effects::defending_player_discards_a_card,
        "Whenever this creature attacks and isn't blocked, defending player discards a card.",
    )],
    ..oracle::ABYSSAL_NIGHTSTALKER
};
