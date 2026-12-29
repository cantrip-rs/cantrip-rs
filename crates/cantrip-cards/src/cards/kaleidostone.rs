use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::draw_a_card, "When this artifact enters, draw a card."),
        mana_ability(
            cost("{5}, {T}").and(SACRIFICE_THIS),
            add_each(&[Mana::W, Mana::U, Mana::B, Mana::R, Mana::G]),
            "{5}, {T}, Sacrifice this artifact: Add {W}{U}{B}{R}{G}.",
        ),
    ],
    ..oracle::KALEIDOSTONE
};
