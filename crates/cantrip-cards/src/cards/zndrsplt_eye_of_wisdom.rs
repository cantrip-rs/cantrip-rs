use cantrip_api::*;
use cantrip_mechanics::triggers::{A_PLAYER_WINS_A_FLIP, BEGINNING_OF_YOUR_COMBAT};
use cantrip_mechanics::{effects, partner_with};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        partner_with!(
            "Okaun, Eye of Chaos",
            "Partner with Okaun, Eye of Chaos (When this creature enters, target player may put Okaun into their hand from their library, then shuffle.)"
        ),
        triggered(
            BEGINNING_OF_YOUR_COMBAT,
            effects::flip_coins_until_you_lose_a_flip,
            "At the beginning of combat on your turn, flip a coin until you lose a flip.",
        ),
        // One card for each flip won, whoever won it (CR 705.2), for the ability's controller.
        triggered(A_PLAYER_WINS_A_FLIP, |g, item| effects::draw(g, item, 1), "Whenever a player wins a coin flip, draw a card."),
    ],
    ..oracle::ZNDRSPLT_EYE_OF_WISDOM
};
