use cantrip_api::*;
use cantrip_mechanics::{card_types, effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::YOUR_UPKEEP, effects::return_first_target_to_battlefield,
            "At the beginning of your upkeep, return target creature card from your graveyard to the battlefield.")
            .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD]),
        triggered(triggers::EACH_OPPONENTS_UPKEEP, effects::that_player_sacrifices::<{ card_types(&[CardType::Creature]) }>,
            "At the beginning of each opponent's upkeep, that player sacrifices a creature of their choice."),
    ],
    ..oracle::SHEOLDRED_WHISPERING_ONE
};
