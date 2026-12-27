use cantrip_api::*;
use cantrip_mechanics::{library, targets, triggers, typecycling};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            library::put_first_target_on_the_bottom,
            "When this creature enters, put target card from an opponent's graveyard on the bottom of their library.",
        )
        .targets(&[targets::CARD_IN_AN_OPPONENTS_GRAVEYARD]),
        typecycling::basic_landcycling(
            mana("{1}{W}"),
            "Basic landcycling {1}{W} ({1}{W}, Discard this card: Search your library for a basic land card, reveal it, put it into your hand, then shuffle.)",
        ),
    ],
    ..oracle::LANDSCAPER_COLOS
};
