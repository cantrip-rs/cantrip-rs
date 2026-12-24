use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers::YOU_GAIN_LIFE};
use cantrip_oracle as oracle;

/// "Whenever you gain life, you may pay {2}. If you do, draw a card" (CR 119.3, 118.12, 121.1): one trigger per life gain event, so
/// gaining 5 at once is one trigger. "{3}{W}: Create a 1/1 white Soldier creature token with lifelink" (CR 111.1, 602.1).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            YOU_GAIN_LIFE,
            |g, item| effects::may_pay_to_draw(g, item, cost("{2}")),
            "Whenever you gain life, you may pay {2}. If you do, draw a card.",
        ),
        ability(cost("{3}{W}"), tokens::create_a_soldier_with_lifelink, "{3}{W}: Create a 1/1 white Soldier creature token with lifelink."),
    ],
    ..oracle::DAWN_OF_HOPE
};

pub static EXTRA: &[&CardDef] = &[&tokens::SOLDIER_LIFELINK];
