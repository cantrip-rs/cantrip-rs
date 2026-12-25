use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // Intervening "if" (CR 603.4): you control a green permanent, the color read through this card's words (CR 612).
    abilities: &[triggered(THIS_ENTERS, |g, item| effects::draw(g, item, 1), "When this creature enters, if you control a green permanent, draw a card.")
        .condition(|q, asker| {
            let green = q.words(asker.source).color(Color::Green);
            q.permanents_of(asker.controller).into_iter().any(|id| q.chars(id).colors.has(green))
        })],
    ..oracle::RHOX_MEDITANT
};
