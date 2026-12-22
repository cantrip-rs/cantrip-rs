use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::protection;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, sacrifice Bog Elemental unless you sacrifice a land." (CR 118.12, 701.21a): any land
/// its controller controls pays, a land token too; a player with no land is not asked, and Bog Elemental goes.
fn sacrifice_unless_you_sacrifice_a_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::sacrifice_this_unless_pay(g, item, sacrifice(1, targets::filters::land))
}

pub static CARD: CardDef = CardDef {
    statics: &[
        protection::from::<{ Color::White as u8 }>("Protection from white"),
    ],
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            sacrifice_unless_you_sacrifice_a_land,
            "At the beginning of your upkeep, sacrifice this creature unless you sacrifice a land.",
        ),
    ],
    ..oracle::BOG_ELEMENTAL
};
