use cantrip_api::*;
use cantrip_mechanics::{effects, targets, transmute::transmute};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Exile up to four target cards from a single graveyard" (CR 115.1, 601.2c, 701.13): one slot of zero to four cards that
    // all lie in one graveyard (CR 608.2b); the targets still legal as this resolves are exiled together (CR 101.4).
    spell: spell(&[targets::CARD_IN_A_GRAVEYARD.between(0, 4).together(targets::IN_A_SINGLE_GRAVEYARD)], effects::exile_targets),
    abilities: &[transmute(
        mana("{1}{B}{B}"),
        "Transmute {1}{B}{B} ({1}{B}{B}, Discard this card: Search your library for a card with the same mana value as this card, reveal it, put it into your hand, then shuffle. Transmute only as a sorcery.)",
    )],
    ..oracle::SHRED_MEMORY
};
