use cantrip_api::*;
use cantrip_mechanics::{flanking, suspend};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[flanking::TRIGGER, suspend::ability(mana("{W}"), "Suspend 3\u{2014}{W}")],
    keywords: Keywords::of(&[Keyword::Flying]),
    suspend: Some(SuspendDef { count: 3, cost: mana("{W}") }),
    ..oracle::KNIGHT_OF_SURSI
};
