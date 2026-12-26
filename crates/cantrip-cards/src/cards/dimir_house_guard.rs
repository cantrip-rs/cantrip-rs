use cantrip_api::*;
use cantrip_mechanics::{regenerate, targets, transmute::transmute};
use cantrip_oracle as oracle;

/// "Sacrifice a creature: Regenerate this creature." (CR 701.19a). Fear is a keyword from the card's JSON. Transmute {1}{B}{B} (CR 702.53a).
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            Cost::sacrifice(1, targets::filters::creature),
            regenerate::this_effect,
            "Sacrifice a creature: Regenerate this creature.",
        ),
        transmute(
            mana("{1}{B}{B}"),
            "Transmute {1}{B}{B} ({1}{B}{B}, Discard this card: Search your library for a card with the same mana value as this card, reveal it, put it into your hand, then shuffle. Transmute only as a sorcery.)",
        ),
    ],
    ..oracle::DIMIR_HOUSE_GUARD
};
