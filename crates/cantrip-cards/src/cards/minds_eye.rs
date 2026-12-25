use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever an opponent draws a card, you may pay {1}. If you do, draw a card." (CR 121.1, 603.2): the trigger is the controller's,
/// the opponent's draw is its event, and the controller may pay {1} to draw one card as it resolves.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::AN_OPPONENT_DRAWS_A_CARD,
        |g, item| effects::may_pay_to_draw(g, item, cost("{1}")),
        "Whenever an opponent draws a card, you may pay {1}. If you do, draw a card.",
    )],
    ..oracle::MINDS_EYE
};
