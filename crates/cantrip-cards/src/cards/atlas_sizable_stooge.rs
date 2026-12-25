use cantrip_api::*;
use cantrip_mechanics::{effects, ferocious, triggers};
use cantrip_oracle as oracle;

/// Gains its controller 1 life for each creature they control with power 4 or greater, counting Atlas itself (CR 603.2, 119.3).
fn gain_life_for_each_creature_with_power_four_or_more(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let n = ferocious::count(g, item.controller) as i32;
    effects::gain_life(g, item, n)
}

/// "Whenever Atlas attacks or blocks, you gain 1 life for each creature you control with power 4 or greater."
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS_OR_BLOCKS,
        gain_life_for_each_creature_with_power_four_or_more,
        "Whenever Atlas attacks or blocks, you gain 1 life for each creature you control with power 4 or greater.",
    )],
    ..oracle::ATLAS_SIZABLE_STOOGE
};
