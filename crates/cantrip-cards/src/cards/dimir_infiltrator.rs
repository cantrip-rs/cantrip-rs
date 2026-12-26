use cantrip_api::*;
use cantrip_mechanics::transmute::transmute;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[transmute(
        mana("{1}{U}{B}"),
        "Transmute {1}{U}{B} ({1}{U}{B}, Discard this card: Search your library for a card with the same mana value as this card, reveal it, put it into your hand, then shuffle. Transmute only as a sorcery.)",
    )],
    ..oracle::DIMIR_INFILTRATOR
};
