use cantrip_api::*;
use cantrip_mechanics::amass::amass_orcs;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

pub static EXTRA: &[&CardDef] = &[&tokens::ORC_ARMY];

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, amass_orcs::<1>, "I \u{2014} Amass Orcs 1."),
        chapter(2, amass_orcs::<2>, "II \u{2014} Amass Orcs 2."),
        chapter(3, effects::creatures_you_control_get_and_gain::<1, 0, { Keywords::of(&[Keyword::Menace]).0 }>, "III \u{2014} Creatures you control get +1/+0 and gain menace until end of turn."),
    ],
    ..oracle::BOOK_OF_MAZARBUL
};
