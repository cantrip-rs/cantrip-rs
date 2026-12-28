use cantrip_api::*;
use cantrip_mechanics::{prevention, targets, untapped_creature_you_control};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        tap_untapped(1, untapped_creature_you_control),
        prevention::prevent_the_next_damage_to_first_target::<1>,
        "Tap an untapped creature you control: Prevent the next 1 damage that would be dealt to target creature this turn.",
    )
    .targets(&[targets::CREATURE])],
    granted_preventions: &[prevention::ANY_DAMAGE.text(
        "Prevent the next 1 damage that would be dealt to target creature this turn.",
    )],
    ..oracle::FIELD_SURGEON
};
