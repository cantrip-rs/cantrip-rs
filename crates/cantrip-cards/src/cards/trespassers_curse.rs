use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::ZONE_CHANGE, |q, source, event| triggers::permanent_enchanted_player_controls_enters(q, source, event, CardType::Creature)),
        effects::that_player_loses_life_you_gain_life::<1>,
        "Whenever a creature enchanted player controls enters, that player loses 1 life and you gain 1 life.",
    )],
    enchant: Some(targets::PLAYER),
    ..oracle::TRESPASSERS_CURSE
};
