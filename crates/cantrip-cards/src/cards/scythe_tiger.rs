use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, sacrifice it unless you sacrifice a land." (CR 608.2c, 701.21a, 118.12): any land its controller
/// controls pays; a player with no land is not asked (CR 118.3), and the Tiger goes.
fn sacrifice_unless_you_sacrifice_a_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::sacrifice_this_unless_pay(g, item, sacrifice(1, targets::filters::land))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        sacrifice_unless_you_sacrifice_a_land,
        "When this creature enters, sacrifice it unless you sacrifice a land.",
    )],
    ..oracle::SCYTHE_TIGER
};
