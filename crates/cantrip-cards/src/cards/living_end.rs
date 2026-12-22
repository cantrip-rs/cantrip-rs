use cantrip_api::*;
use cantrip_mechanics::suspend;
use cantrip_oracle as oracle;

/// "Each player exiles all creature cards from their graveyard, then sacrifices all creatures they control, then puts all cards
/// they exiled this way onto the battlefield." The same spell as Living Death.
pub static CARD: CardDef = CardDef {
    spell: super::living_death::CARD.spell,
    abilities: &[suspend::ability(mana("{2}{B}{B}"), "Suspend 3\u{2014}{2}{B}{B}")],
    suspend: Some(SuspendDef { count: 3, cost: mana("{2}{B}{B}") }),
    ..oracle::LIVING_END
};
