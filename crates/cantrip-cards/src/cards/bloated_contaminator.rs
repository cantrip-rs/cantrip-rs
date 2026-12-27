use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER};
use cantrip_oracle as oracle;

/// "Whenever this creature deals combat damage to a player, proliferate." (CR 603.2, 701.34a). Trample and toxic 1 are in the content.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        DEALS_COMBAT_DAMAGE_TO_PLAYER,
        effects::proliferate,
        "Whenever this creature deals combat damage to a player, proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)",
    )],
    ..oracle::BLOATED_CONTAMINATOR
};
