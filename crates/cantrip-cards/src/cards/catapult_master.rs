use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, untapped_subtype_you_control};
use cantrip_oracle as oracle;

/// "Tap five untapped Soldiers you control: Exile target creature." (CR 118.3, 115.1, 608.2c): five permanents with the subtype,
/// the Master itself among them. The cost has no {T} symbol, so a Soldier that came under your control this turn may be tapped
/// (CR 302.6). A tapped Soldier does not count.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        Cost::tap_untapped(5, untapped_subtype_you_control::<{ lands::sub(Subtype::Soldier) }>),
        effects::exile_first_target,
        "Tap five untapped Soldiers you control: Exile target creature.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::CATAPULT_MASTER
};
