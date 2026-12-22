use cantrip_api::*;
use cantrip_mechanics::{damage_each_target, surge, targets};
use cantrip_oracle as oracle;

/// "Fall of the Titans deals X damage to each of up to two targets." (CR 120.3, 601.2c): X is the value announced as the spell was
/// cast, the same for each target. Each target still legal as it resolves takes it, all dealt together (CR 608.2b, 120.2); a target
/// that has become illegal is left out.
fn deal_x_to_each(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_each_target(g, item, u32::from(item.x));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY.between(0, 2)], deal_x_to_each),
    ways: &[surge::way(mana("{X}{R}"), "Surge {X}{R}")],
    ..oracle::FALL_OF_THE_TITANS
};
