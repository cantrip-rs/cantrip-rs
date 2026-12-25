use cantrip_api::*;
use cantrip_mechanics::{effects, statics, suspend, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[characteristic_defining(
        Layer::PtDefine,
        statics::power_and_toughness_are_cards_in_your_hand,
        "Aeon Chronicler's power and toughness are each equal to the number of cards in your hand.",
    )
    .lost_pt(0, 0)],
    abilities: &[
        suspend::x_ability(mana("{X}{3}{U}"), "Suspend X\u{2014}{X}{3}{U}. X can't be 0."),
        triggered(
            triggers::TIME_COUNTER_REMOVED_FROM_THIS_IN_EXILE,
            |g, item| effects::draw(g, item, 1),
            "Whenever a time counter is removed from this card while it's exiled, draw a card.",
        ),
    ],
    suspend: Some(SuspendDef { count: 0, cost: mana("{X}{3}{U}") }),
    x_cant_be_zero: true,
    ..oracle::AEON_CHRONICLER
};
