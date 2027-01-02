use cantrip_api::*;
use cantrip_mechanics::{attach, targets, triggers};
use cantrip_oracle as oracle;

/// "Enchant creature. At the beginning of each upkeep, tap enchanted creature." (CR 303.4, 603.2, 701.26a).
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(triggers::EACH_UPKEEP, attach::tap_enchanted, "At the beginning of each upkeep, tap enchanted creature.")],
    ..oracle::CURSE_OF_CHAINS
};
