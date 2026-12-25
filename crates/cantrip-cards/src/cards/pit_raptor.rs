use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, sacrifice this creature unless you pay {2}{B}{B}." (CR 118.12a, 701.21a).
fn sacrifice_creature_unless_pay_2bb(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::sacrifice_this_unless_pay(g, item, cost("{2}{B}{B}"))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            sacrifice_creature_unless_pay_2bb,
            "At the beginning of your upkeep, sacrifice this creature unless you pay {2}{B}{B}.",
        ),
    ],
    ..oracle::PIT_RAPTOR
};
