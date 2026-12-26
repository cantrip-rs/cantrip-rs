use cantrip_api::*;
use cantrip_mechanics::flanking;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "This creature can't block." (CR 509.1b)
    keywords: Keywords::of(&[Keyword::CantBlock]),
    abilities: &[flanking::TRIGGER],
    ..oracle::FALLEN_ASKARI
};
