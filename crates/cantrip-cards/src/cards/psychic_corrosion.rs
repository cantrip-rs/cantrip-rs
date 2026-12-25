use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::YOU_DRAW_A_CARD;
use cantrip_oracle as oracle;

/// "Whenever you draw a card, each opponent mills two cards." (CR 701.17a): one trigger for each card you draw, and every
/// opponent mills two together.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(YOU_DRAW_A_CARD, effects::each_opponent_mills::<2>, "Whenever you draw a card, each opponent mills two cards.")],
    ..oracle::PSYCHIC_CORROSION
};
