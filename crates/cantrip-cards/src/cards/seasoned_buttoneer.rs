use cantrip_api::*;
use cantrip_mechanics::attractions;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef { abilities: &[attractions::THIS_CREATURE_ENTERS_OPEN_AN_ATTRACTION], ..oracle::SEASONED_BUTTONEER };
