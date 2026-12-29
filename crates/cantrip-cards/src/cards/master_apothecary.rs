use cantrip_api::*;
use cantrip_mechanics::{lands, prevention, targets, untapped_subtype_you_control};
use cantrip_oracle as oracle;

/// "Tap an untapped Cleric you control: Prevent the next 2 damage that would be dealt to any target this turn" (CR 615.7, 602.2). Any
/// untapped Cleric, Master Apothecary itself included (as Arachnus Spinner's Spider).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        tap_untapped(1, untapped_subtype_you_control::<{ lands::sub(Subtype::Cleric) }>),
        prevention::prevent_the_next_damage_to_first_target::<2>,
        "Tap an untapped Cleric you control: Prevent the next 2 damage that would be dealt to any target this turn.",
    )
    .targets(&[targets::ANY])],
    granted_preventions: &[prevention::ANY_DAMAGE.text("Prevent the next 2 damage that would be dealt to any target this turn.")],
    ..oracle::MASTER_APOTHECARY
};
