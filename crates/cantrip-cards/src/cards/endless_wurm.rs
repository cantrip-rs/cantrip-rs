use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, sacrifice this creature unless you sacrifice an enchantment." (CR 118.12a, 701.21a): any
/// enchantment its controller controls pays; with none, Endless Wurm is sacrificed.
fn sacrifice_creature_unless_sacrifice_enchantment(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::sacrifice_this_unless_pay(g, item, sacrifice(1, targets::filters::enchantment))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            sacrifice_creature_unless_sacrifice_enchantment,
            "At the beginning of your upkeep, sacrifice this creature unless you sacrifice an enchantment.",
        ),
    ],
    ..oracle::ENDLESS_WURM
};
