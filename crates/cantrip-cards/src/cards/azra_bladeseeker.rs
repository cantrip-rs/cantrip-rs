use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        // The engine plays no games between teams, so "each player on your team" is its controller alone (CR 102.3, 810.1).
        |g, item| effects::may_discard_to_draw(g, item, 1),
        "When this creature enters, each player on your team may discard a card, then each player who discarded a card this way draws a card.",
    )],
    ..oracle::AZRA_BLADESEEKER
};
