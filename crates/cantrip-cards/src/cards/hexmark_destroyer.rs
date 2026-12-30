use cantrip_api::*;
use cantrip_mechanics::unearth;
use cantrip_oracle as oracle;

/// Multi-threat Eliminator (an ability word, CR 207.2c): "This creature can't be blocked except by six or more creatures" (CR 509.1b,
/// `Chars::minimum_blockers`). Unearth {4}{B}{B} (CR 702.84).
pub static CARD: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::CantBeBlockedExceptBySixOrMore]),
    abilities: &[unearth::ability(mana("{4}{B}{B}"), "Unearth {4}{B}{B}")],
    delayed: &[unearth::EXILE],
    ..oracle::HEXMARK_DESTROYER
};
