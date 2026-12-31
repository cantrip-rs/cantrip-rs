use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, untapped_subtype_you_control};
use cantrip_oracle as oracle;

/// "Tap four untapped Advisors you control" is a cost without the {T} symbol, so summoning-sick Advisors pay it, this one among
/// them (CR 602.2, 302.6; the rulings). "A deck can have any number of cards named Persistent Petitioners" is a deck
/// construction rule (CR 100.2a), read from the card's text by the deck checks, not by any code here.
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{1}").and(TAP), effects::target_player_mills::<1>, "{1}, {T}: Target player mills a card.")
            .targets(&[targets::PLAYER]),
        ability(
            tap_untapped(4, untapped_subtype_you_control::<{ lands::sub(Subtype::Advisor) }>),
            effects::target_player_mills::<12>,
            "Tap four untapped Advisors you control: Target player mills twelve cards.",
        )
        .targets(&[targets::PLAYER]),
    ],
    ..oracle::PERSISTENT_PETITIONERS
};
