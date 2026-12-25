use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::creature_cards_put_into_your_graveyard),
            effects::venture_into_the_dungeon,
            "Whenever one or more creature cards are put into your graveyard from anywhere, venture into the dungeon. This ability triggers only once each turn.",
        )
        .once_per_batch()
        .triggers_each_turn(1),
        triggered(
            triggers::YOU_COMPLETE_A_DUNGEON,
            effects::return_first_target_to_battlefield,
            "Create Undead \u{2014} Whenever you complete a dungeon, return target creature card from your graveyard to the battlefield.",
        )
        .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD]),
    ],
    ..oracle::SEFRIS_OF_THE_HIDDEN_WAYS
};
