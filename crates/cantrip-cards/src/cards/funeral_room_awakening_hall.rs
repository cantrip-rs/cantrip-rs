//! Funeral Room // Awakening Hall, a Room (CR 709.5): each door is only what its text does; the engine gives the Room the
//! abilities of its unlocked doors (`layers::doors`).

use cantrip_api::*;
use cantrip_mechanics::{effects, graveyards, triggers};
use cantrip_oracle as oracle;

pub static FUNERAL_ROOM: CardDef = CardDef {
    abilities: &[triggered(
        triggers::CREATURE_YOU_CONTROL_DIES,
        effects::each_opponent_loses_1_life_you_gain_1,
        "Whenever a creature you control dies, each opponent loses 1 life and you gain 1 life.",
    )],
    ..oracle::FUNERAL_ROOM
};

pub static AWAKENING_HALL: CardDef = CardDef {
    abilities: &[triggered(triggers::YOU_UNLOCK_THIS_RIGHT_DOOR, graveyards::return_all_creature_cards_from_your_graveyard, "When you unlock this door, return all creature cards from your graveyard to the battlefield.")],
    ..oracle::AWAKENING_HALL
};

pub static CARD: CardDef = CardDef { split: Some((&FUNERAL_ROOM, &AWAKENING_HALL)), ..oracle::FUNERAL_ROOM_AWAKENING_HALL };

pub static EXTRA: &[&CardDef] = &[&FUNERAL_ROOM, &AWAKENING_HALL];
