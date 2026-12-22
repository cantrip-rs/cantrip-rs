use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// The Adventure, Alter Fate: "Return target creature card from your graveyard to your hand." (CR 716)
pub static ALTER_FATE: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD], effects::return_first_target_to_hand),
    ..oracle::ALTER_FATE
};

/// "This creature can't block." (CR 604.1, 509.1b). Flying is listed here too, since this list replaces the JSON's keywords
/// (as Starscape Cleric does).
pub static CARD: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::Flying, Keyword::CantBlock]),
    adventure: Some(&ALTER_FATE),
    ..oracle::ORDER_OF_MIDNIGHT
};

pub static EXTRA: &[&CardDef] = &[&ALTER_FATE];
