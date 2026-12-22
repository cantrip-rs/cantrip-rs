use cantrip_api::*;
use cantrip_mechanics::{effects, triggers, unearth};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::each_player_discards_a_card, "When this creature enters, each player discards a card."),
        unearth::ability(mana("{1}{B}"), "Unearth {1}{B}"),
    ],
    delayed: &[unearth::EXILE],
    ..oracle::ROTTING_RATS
};
