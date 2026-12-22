use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, untapped_subtype_you_control};
use cantrip_oracle as oracle;

/// "Tap an untapped Merfolk you control: Target player mills a card." (CR 602.2, 118.3, 701.17a, 205.3m): the tap is a cost
/// that is not the {T} symbol, so a summoning-sick Merfolk may pay it (CR 302.6 limits only a creature's own {T}), and the
/// Drowner may tap itself for it. The Merfolk is any untapped one the controller controls, the Drowner among them.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        tap_untapped(1, untapped_subtype_you_control::<{ lands::sub(Subtype::Merfolk) }>),
        effects::target_player_mills::<1>,
        "Tap an untapped Merfolk you control: Target player mills a card.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::DROWNER_OF_SECRETS
};
