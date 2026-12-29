use cantrip_api::*;
use cantrip_mechanics::{effects, morph, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, sacrifice this creature unless you pay {G}{G}" (CR 503.1a, 118.12).
fn sacrifice_this_unless_pay_gg(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::sacrifice_this_unless_pay(g, item, cost("{G}{G}"))
}

/// Morph {7}{G}{G} (CR 702.37).
pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{7}{G}{G}")), "Morph {7}{G}{G}")],
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        sacrifice_this_unless_pay_gg,
        "At the beginning of your upkeep, sacrifice this creature unless you pay {G}{G}.",
    )],
    ..oracle::KROSAN_CLOUDSCRAPER
};
