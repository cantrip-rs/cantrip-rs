use cantrip_api::*;
use cantrip_mechanics::{effects, lands, untapped_subtype_you_control};
use cantrip_oracle as oracle;

/// The {T} of the cost taps this creature, so the Ally tapped beside it is always another one (CR 118.3, 602.2b).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP.and(tap_untapped(1, untapped_subtype_you_control::<{ lands::sub(Subtype::Ally) }>)),
        effects::draw_a_card_and_lose_1_life,
        "Cohort — {T}, Tap an untapped Ally you control: You draw a card and you lose 1 life.",
    )],
    ..oracle::MALAKIR_SOOTHSAYER
};
