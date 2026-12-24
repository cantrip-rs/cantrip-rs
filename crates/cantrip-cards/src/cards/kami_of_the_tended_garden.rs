use cantrip_api::*;
use cantrip_mechanics::{effects, soulshift, triggers};
use cantrip_oracle as oracle;

/// "Sacrifice this creature unless you pay {G}." (CR 118.12a, 701.21a)
fn sacrifice_unless_g(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::sacrifice_this_unless_pay(g, item, cost("{G}"))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            sacrifice_unless_g,
            "At the beginning of your upkeep, sacrifice this creature unless you pay {G}.",
        ),
        soulshift::trigger::<3>("Soulshift 3"),
    ],
    ..oracle::KAMI_OF_THE_TENDED_GARDEN
};
