use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, sacrifice this creature unless you pay {2}." (CR 608.2, 701.21a, 118.1).
fn sacrifice_unless_pay_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::sacrifice_this_unless_pay(g, item, cost("{2}"))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            sacrifice_unless_pay_two,
            "At the beginning of your upkeep, sacrifice this creature unless you pay {2}.",
        ),
    ],
    ..oracle::MOLTING_HARPY
};
