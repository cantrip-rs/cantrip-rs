use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::{YOUR_DRAW_STEP, YOUR_END_STEP}};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(YOUR_DRAW_STEP, |g, item| effects::draw(g, item, 1), "At the beginning of your draw step, draw an additional card."),
        triggered(
            YOUR_END_STEP,
            |g, item| {
                g.discard_hand(item.controller);
                Ok(())
            },
            "At the beginning of your end step, discard your hand.",
        ),
    ],
    ..oracle::AVARICIOUS_DRAGON
};
