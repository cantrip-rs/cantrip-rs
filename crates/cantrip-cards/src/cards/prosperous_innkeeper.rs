use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::tokens;
use cantrip_mechanics::triggers;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, tokens::create_a_treasure, "When this creature enters, create a Treasure token. (It's an artifact with \"{T}, Sacrifice this token: Add one mana of any color.\")"),
        triggered(
        triggers::ANOTHER_CREATURE_YOU_CONTROL_ENTERS,
        |g, item| effects::gain_life(g, item, 1),
        "Whenever another creature you control enters, you gain 1 life.",
    ),
    ],
    ..oracle::PROSPEROUS_INNKEEPER
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
