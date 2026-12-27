use cantrip_api::*;
use cantrip_mechanics::{effects, hand, library, targets, triggers};
use cantrip_oracle as oracle;

pub static BACK: CardDef = CardDef {
    abilities: &[
        ability(discard(1, targets::filters::land), effects::damage_first_target::<2>, "Discard a land card: Pyre of the World Tree deals 2 damage to any target.")
            .targets(&[targets::ANY]),
        triggered(
            triggers::YOU_DISCARD_A_LAND_CARD,
            library::exile_top_card_play_this_turn,
            "Whenever you discard a land card, exile the top card of your library. You may play that card this turn.",
        ),
    ],
    ..oracle::PYRE_OF_THE_WORLD_TREE
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        hand::exile_your_hand_draw_that_many_and_may_play_the_exiled,
        "When this Siege enters, exile all cards from your hand, then draw that many cards. Until the end of your next turn, you may play cards exiled this way.",
    )],
    back: Some(&BACK),
    ..oracle::INVASION_OF_KALDHEIM
};
