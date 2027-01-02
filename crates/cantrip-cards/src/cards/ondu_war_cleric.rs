use cantrip_api::*;
use cantrip_mechanics::{effects, lands, untapped_subtype_you_control};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{T}").and(tap_untapped(1, untapped_subtype_you_control::<{ lands::sub(Subtype::Ally) }>)),
        effects::gain_life_amount::<2>,
        "Cohort — {T}, Tap an untapped Ally you control: You gain 2 life.",
    )],
    ..oracle::ONDU_WAR_CLERIC
};
