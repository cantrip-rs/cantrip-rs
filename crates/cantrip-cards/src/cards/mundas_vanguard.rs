use cantrip_api::*;
use cantrip_mechanics::{effects, lands, untapped_subtype_you_control};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP.and(tap_untapped(1, untapped_subtype_you_control::<{ lands::sub(Subtype::Ally) }>)),
        effects::plus_one_counter_on_each_creature_you_control,
        "Cohort \u{2014} {T}, Tap an untapped Ally you control: Put a +1/+1 counter on each creature you control.",
    )],
    ..oracle::MUNDAS_VANGUARD
};
