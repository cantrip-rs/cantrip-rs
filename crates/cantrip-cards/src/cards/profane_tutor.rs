use cantrip_api::*;
use cantrip_mechanics::suspend;
use cantrip_oracle as oracle;

/// "Search your library for a card, put that card into your hand, then shuffle." The same spell as Demonic Tutor (CR 701.23d-e).
pub static CARD: CardDef = CardDef {
    spell: super::demonic_tutor::CARD.spell,
    abilities: &[suspend::ability(mana("{1}{B}"), "Suspend 2\u{2014}{1}{B}")],
    suspend: Some(SuspendDef { count: 2, cost: mana("{1}{B}") }),
    ..oracle::PROFANE_TUTOR
};
