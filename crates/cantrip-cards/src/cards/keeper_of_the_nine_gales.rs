use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, untapped_subtype_you_control};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        // "{T}, Tap two untapped Birds you control": Keeper's own {T} plus two other untapped Birds (Keeper is already tapped).
        TAP.and(tap_untapped(2, untapped_subtype_you_control::<{ lands::sub(Subtype::Bird) }>)),
        effects::return_first_target_to_hand,
        "{T}, Tap two untapped Birds you control: Return target permanent to its owner's hand.",
    )
    .targets(&[targets::PERMANENT])],
    ..oracle::KEEPER_OF_THE_NINE_GALES
};
