use cantrip_api::*;
use cantrip_mechanics::{effects, suspend, targets};
use cantrip_oracle as oracle;

/// "Shivan Meteor deals 13 damage to target creature." (CR 120.3). Suspend 2 (CR 702.62a): the bolt-like spell is cast for
/// free from exile when its last time counter comes off.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::damage_first_target::<13>),
    abilities: &[suspend::ability(mana("{1}{R}{R}"), "Suspend 2\u{2014}{1}{R}{R}")],
    suspend: Some(SuspendDef { count: 2, cost: mana("{1}{R}{R}") }),
    ..oracle::SHIVAN_METEOR
};
