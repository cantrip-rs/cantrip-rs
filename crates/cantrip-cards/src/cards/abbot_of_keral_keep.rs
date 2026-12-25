use cantrip_api::*;
use cantrip_mechanics::{library, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::PROWESS,
        triggered(
            triggers::THIS_ENTERS,
            library::exile_top_card_play_this_turn,
            "When this creature enters, exile the top card of your library. Until end of turn, you may play that card.",
        ),
    ],
    ..oracle::ABBOT_OF_KERAL_KEEP
};
