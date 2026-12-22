use cantrip_api::*;
use cantrip_mechanics::{effects, suspend, targets};
use cantrip_oracle as oracle;

/// "Rift Bolt deals 3 damage to any target." (CR 120.3). Suspend 1 (CR 702.62a): the one time counter comes off at the
/// next upkeep, and the bolt is cast for free from exile then.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY], effects::damage_first_target::<3>),
    abilities: &[suspend::ability(mana("{R}"), "Suspend 1\u{2014}{R}")],
    suspend: Some(SuspendDef { count: 1, cost: mana("{R}") }),
    ..oracle::RIFT_BOLT
};
