use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +2/+0 until end of turn." (CR 611.2a): one pump on the target as the Adventure resolves
/// (`effects::target_creature_gets`). The Adventure is then exiled (CR 716.3d).
pub static BOULDER_RUSH: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::target_creature_gets::<2, 0>),
    ..oracle::BOULDER_RUSH
};

pub static CARD: CardDef = CardDef {
    // "This creature can't block." (CR 604.1, 509.1b)
    keywords: Keywords::of(&[Keyword::CantBlock]),
    adventure: Some(&BOULDER_RUSH),
    ..oracle::RIMROCK_KNIGHT
};

pub static EXTRA: &[&CardDef] = &[&BOULDER_RUSH];
