use cantrip_api::*;
use cantrip_mechanics::undying;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "This creature can block only creatures with flying."
    keywords: Keywords::of(&[Keyword::Flying, Keyword::CanBlockOnlyCreaturesWithFlying]),
    // "Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the battlefield under its owner's control with a +1/+1 counter on it.)"
    abilities: &[undying::trigger("Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the battlefield under its owner's control with a +1/+1 counter on it.)")],
    ..oracle::STORMBOUND_GEIST
};
