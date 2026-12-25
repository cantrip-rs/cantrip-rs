use cantrip_api::*;
use cantrip_mechanics::renown;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "This creature can't be blocked by more than one creature" (CR 509.1b).
    keywords: Keywords::of(&[Keyword::CantBeBlockedByMoreThanOne]),
    abilities: &[renown::renown::<6>("Renown 6 (When this creature deals combat damage to a player, if it isn't renowned, put six +1/+1 counters on it and it becomes renowned.)")],
    ..oracle::OUTLAND_COLOSSUS
};
