use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "Haste" (from the printed keyword). "When this creature enters, create a 1/1 red Phyrexian Goblin creature token." (CR 603.6a).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        tokens::create_phyrexian_goblins::<1>,
        "When this creature enters, create a 1/1 red Phyrexian Goblin creature token.",
    )],
    ..oracle::CHIMNEY_RABBLE
};

pub static EXTRA: &[&CardDef] = &[&tokens::PHYREXIAN_GOBLIN];
