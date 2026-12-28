use cantrip_api::*;
use cantrip_mechanics::effects::may_draw_two;
use cantrip_mechanics::triggers::AN_OPPONENT_DRAWS_A_CARD;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Whenever an opponent draws a card": once for each card drawn (its ruling); a draw a replacement effect replaced was
    // not made (CR 614.6), so it triggers nothing.
    abilities: &[triggered(AN_OPPONENT_DRAWS_A_CARD, may_draw_two, "Whenever an opponent draws a card, you may draw two cards.")],
    ..oracle::CONSECRATED_SPHINX
};
