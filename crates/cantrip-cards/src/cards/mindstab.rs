use cantrip_api::*;
use cantrip_mechanics::{effects, suspend, targets};
use cantrip_oracle as oracle;

/// "Target player discards three cards." (CR 701.9a). Suspend 4 (CR 702.62a): cast for free from exile at the last upkeep.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], effects::target_player_discards::<3>),
    abilities: &[suspend::ability(mana("{B}"), "Suspend 4\u{2014}{B}")],
    suspend: Some(SuspendDef { count: 4, cost: mana("{B}") }),
    ..oracle::MINDSTAB
};
