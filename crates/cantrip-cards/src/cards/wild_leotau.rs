use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, sacrifice this creature unless you pay {G}." (CR 701.21a, 118.1).
fn sacrifice_creature_unless_pay_g(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::sacrifice_this_unless_pay(g, item, cost("{G}"))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            sacrifice_creature_unless_pay_g,
            "At the beginning of your upkeep, sacrifice this creature unless you pay {G}.",
        ),
    ],
    ..oracle::WILD_LEOTAU
};
