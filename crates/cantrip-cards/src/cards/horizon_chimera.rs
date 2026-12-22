use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::YOU_DRAW_A_CARD;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(YOU_DRAW_A_CARD, |g, item| effects::gain_life(g, item, 1), "Whenever you draw a card, you gain 1 life."),
    ],
    ..oracle::HORIZON_CHIMERA
};
