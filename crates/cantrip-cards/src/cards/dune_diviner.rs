use cantrip_api::*;
use cantrip_mechanics::{effects, lands, untapped_subtype_you_control};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}").and(tap_untapped(1, untapped_subtype_you_control::<{ lands::sub(Subtype::Desert) }>)),
        effects::gain_life_amount::<1>,
        "{1}, Tap an untapped Desert you control: You gain 1 life.",
    )],
    ..oracle::DUNE_DIVINER
};
