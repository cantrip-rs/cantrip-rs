use cantrip_api::*;
use cantrip_mechanics::rampage;
use cantrip_oracle as oracle;

/// "Trample; rampage 2" (CR 702.19, 702.23a) and "This creature can't be blocked except by three or more creatures" (CR 509.1b).
pub static CARD: CardDef = CardDef {
    abilities: &[rampage::trigger::<2>("Rampage 2")],
    keywords: Keywords::of(&[Keyword::Trample, Keyword::CantBeBlockedExceptByThreeOrMore]),
    ..oracle::GORILLA_BERSERKERS
};
