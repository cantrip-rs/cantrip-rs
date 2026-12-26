use cantrip_api::*;
use cantrip_mechanics::{flashback, tokens, untapped_white_creature_you_control};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], tokens::create_birds::<2>),
    ways: &[flashback::way(tap_untapped(3, untapped_white_creature_you_control), "Flashback\u{2014}Tap three untapped white creatures you control. (You may cast this card from your graveyard for its flashback cost. Then exile it.)")],
    ..oracle::BATTLE_SCREECH
};

pub static EXTRA: &[&CardDef] = &[&tokens::BIRD];
