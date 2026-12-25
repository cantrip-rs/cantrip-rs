use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "When this artifact enters or is put into a graveyard from the battlefield" (CR 603.6a, 603.10a): one ability on both events,
/// the second looked back on as the artifact last existed, as Ichor Wellspring's draw is.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS_OR_DIES,
        tokens::create_a_treasure,
        "When this artifact enters or is put into a graveyard from the battlefield, create a Treasure token. (It's an artifact with \"{T}, Sacrifice this token: Add one mana of any color.\")",
    )],
    ..oracle::PRIZED_STATUE
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
