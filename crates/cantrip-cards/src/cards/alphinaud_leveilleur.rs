use cantrip_api::*;
use cantrip_mechanics::{effects, flurry, partner_with};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        partner_with!("Alisaie Leveilleur", "Partner with Alisaie Leveilleur (When this creature enters, target player may put Alisaie Leveilleur into their hand from their library, then shuffle.)"),
        // "Eukrasia" is an ability word over flurry's trigger (CR 207.2c).
        flurry::trigger("Eukrasia \u{2014} Whenever you cast your second spell each turn, draw a card.", |g, item| effects::draw(g, item, 1)),
    ],
    ..oracle::ALPHINAUD_LEVEILLEUR
};
