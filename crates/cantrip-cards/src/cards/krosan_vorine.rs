use cantrip_api::*;
use cantrip_mechanics::provoke;
use cantrip_oracle as oracle;

/// "This creature can't be blocked by more than one creature" (CR 509.1b): the most blockers it may have is one.
pub static CARD: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::CantBeBlockedByMoreThanOne]),
    abilities: &[provoke::TRIGGER],
    ..oracle::KROSAN_VORINE
};
