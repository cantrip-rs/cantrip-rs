use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, untapped_subtype_you_control};
use cantrip_oracle as oracle;

/// "Tap an untapped Dwarf you control: Target creature gets +2/+0 until end of turn." (CR 118.3, 611.2a): the cost has no
/// {T}, so the Bloodboiler itself and a Dwarf that came under your control this turn may be tapped (CR 302.6).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        Cost::tap_untapped(1, untapped_subtype_you_control::<{ lands::sub(Subtype::Dwarf) }>),
        effects::target_creature_gets::<2, 0>,
        "Tap an untapped Dwarf you control: Target creature gets +2/+0 until end of turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::DWARVEN_BLOODBOILER
};
