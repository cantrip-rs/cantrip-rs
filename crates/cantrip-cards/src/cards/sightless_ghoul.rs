use cantrip_api::*;
use cantrip_mechanics::undying;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "This creature can't block." (CR 604.1, 509.1b)
    keywords: Keywords::of(&[Keyword::CantBlock]),
    // "Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the battlefield under its owner's control with a +1/+1 counter on it.)"
    abilities: &[undying::trigger("Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the battlefield under its owner's control with a +1/+1 counter on it.)")],
    ..oracle::SIGHTLESS_GHOUL
};
