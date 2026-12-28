use cantrip_api::*;
use cantrip_mechanics::{damage_each_target, targets};
use cantrip_oracle as oracle;

/// "Crackle with Power deals five times X damage to each of up to X targets." (CR 107.3a, 120.3, 608.2b): X is the value
/// announced for {X}{X}{X}; every target still legal takes five times it, all dealt together.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_each_target(g, item, 5 * item.x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY.between(0, TargetSpec::COUNTED)], effect),
    ..oracle::CRACKLE_WITH_POWER
};
