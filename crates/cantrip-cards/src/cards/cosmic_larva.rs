use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, sacrifice this creature unless you sacrifice two lands." (CR 118.12, 701.21a): two lands its
/// controller controls pay, land tokens too; a player with fewer than two lands is not asked, and Cosmic Larva goes.
fn sacrifice_unless_you_sacrifice_two_lands(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::sacrifice_this_unless_pay(g, item, sacrifice(2, targets::filters::land))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        sacrifice_unless_you_sacrifice_two_lands,
        "At the beginning of your upkeep, sacrifice this creature unless you sacrifice two lands.",
    )],
    ..oracle::COSMIC_LARVA
};
