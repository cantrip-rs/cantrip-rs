use cantrip_api::*;
use cantrip_mechanics::{effects, greatest_power, targets};
use cantrip_oracle as oracle;

/// "X is the greatest power among creatures you control as you cast this spell" (CR 601.2d): read as the damage is divided and
/// fixed then; 0 with no creature or only negative powers (CR 107.1b).
fn greatest_power_among_your_creatures(q: &dyn Query, asker: &Asker, _: u32) -> u32 {
    greatest_power::among_creatures_you_control(q, asker.controller).max(0) as u32
}

/// "Monstrous Onslaught deals X damage divided as you choose among any number of target creatures" (CR 601.2c, 601.2d, 120.3):
/// each target is assigned at least 1 as the spell is cast; a share for a target that became illegal isn't dealt.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.between(0, TargetSpec::ANY_NUMBER)], effects::damage_divided_among_targets),
    divide: Some(Divide { total: TargetSpec::COUNTED, reads: Some(greatest_power_among_your_creatures) }),
    ..oracle::MONSTROUS_ONSLAUGHT
};
