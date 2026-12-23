use cantrip_api::*;
use cantrip_mechanics::triggers::{THIS_LEAVES, YOU_DRAW_A_CARD};
use cantrip_mechanics::{effects, partner_with};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        partner_with!(
            "Pir, Imaginative Rascal",
            "Partner with Pir, Imaginative Rascal (When this creature enters, target player may put Pir into their hand from their library, then shuffle.)"
        ),
        // "Whenever you draw a card, put a +1/+1 counter on Toothy." (CR 121.2, 122.1): one counter for each draw by its controller.
        triggered(YOU_DRAW_A_CARD, effects::plus_one_counter_on_this, "Whenever you draw a card, put a +1/+1 counter on Toothy."),
        triggered(THIS_LEAVES, effects::draw_a_card_for_each_plus_one_counter_on_this, "When Toothy leaves the battlefield, draw a card for each +1/+1 counter on it."),
    ],
    ..oracle::TOOTHY_IMAGINARY_FRIEND
};
