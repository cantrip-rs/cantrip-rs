use cantrip_api::*;
use cantrip_mechanics::{effects, regenerate, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            effects::each_player_discards_a_card,
            "When this creature enters, each player discards a card.",
        ),
        ability(discard_cards(1), regenerate::this_effect, "Discard a card: Regenerate this creature."),
    ],
    ..oracle::EARSPLITTING_RATS
};
