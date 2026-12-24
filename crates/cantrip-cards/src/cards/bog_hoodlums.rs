use cantrip_api::*;
use cantrip_mechanics::{clash, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "This creature can't block." (CR 604.1, 509.1b)
    keywords: Keywords::of(&[Keyword::CantBlock]),
    abilities: &[triggered(THIS_ENTERS, clash::grow_if_you_win, "When this creature enters, clash with an opponent. If you win, put a +1/+1 counter on this creature.")],
    ..oracle::BOG_HOODLUMS
};
