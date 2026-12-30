use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

// "This creature can't be blocked by more than one creature" (CR 509.1b): the most blockers it may have is one.
pub static BACK: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::CantBeBlockedByMoreThanOne]),
    ..oracle::SINUOUS_PREDATOR
};

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{4}{G}"), effects::transform_self, "{4}{G}: Transform this creature.")],
    back: Some(&BACK),
    ..oracle::KESSIG_PROWLER
};
