use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_mechanics::triggers::THIS_DIES;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Deathtouch",
    ],
    abilities: &[
        triggered(THIS_DIES, tokens::create_a_treasure, "When this creature dies, create a Treasure token. (It's an artifact with \"{T}, Sacrifice this token: Add one mana of any color.\")"),
    ],
    ..oracle::JEWEL_EYED_COBRA
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
