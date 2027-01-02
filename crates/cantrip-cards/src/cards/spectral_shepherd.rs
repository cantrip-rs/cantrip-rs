use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets};
use cantrip_oracle as oracle;

/// "{1}{U}: Return target Spirit you control to its owner's hand." (CR 115.1, 400.3, 608.2b): the target is a Spirit permanent you
/// control, this creature included if it is one, and it goes to its owner's hand.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{U}"),
        effects::return_first_target_to_hand,
        "{1}{U}: Return target Spirit you control to its owner's hand.",
    )
    .targets(&[target(targets::permanent_of_subtype_you_control::<{ lands::sub(Subtype::Spirit) }>)])],
    ..oracle::SPECTRAL_SHEPHERD
};
