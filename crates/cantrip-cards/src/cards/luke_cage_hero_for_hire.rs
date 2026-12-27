use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_mechanics::triggers::BEGINNING_OF_YOUR_COMBAT;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        BEGINNING_OF_YOUR_COMBAT,
        tokens::create_a_treasure,
        "At the beginning of combat on your turn, create a Treasure token.",
    )],
    ..oracle::LUKE_CAGE_HERO_FOR_HIRE
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
