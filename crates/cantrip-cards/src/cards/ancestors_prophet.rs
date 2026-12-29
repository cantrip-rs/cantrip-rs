use cantrip_api::*;
use cantrip_mechanics::{effects, lands, untapped_subtype_you_control};
use cantrip_oracle as oracle;

/// "Tap five untapped Clerics you control: You gain 10 life." (CR 118.3, 119.3): any five permanents with the type, the Prophet
/// itself among them. The cost has no {T} symbol, so a Cleric that came under your control this turn may be tapped (CR 302.6 and
/// its ruling).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        Cost::tap_untapped(5, untapped_subtype_you_control::<{ lands::sub(Subtype::Cleric) }>),
        effects::gain_life_amount::<10>,
        "Tap five untapped Clerics you control: You gain 10 life.",
    )],
    ..oracle::ANCESTORS_PROPHET
};
