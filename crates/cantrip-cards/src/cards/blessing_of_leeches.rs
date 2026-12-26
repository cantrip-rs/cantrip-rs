use cantrip_api::*;
use cantrip_mechanics::{regenerate, targets, triggers::YOUR_UPKEEP};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, you lose 1 life." (CR 503.1a, 119.4): the Aura's controller, as the trigger resolves.
fn you_lose_one_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.lose_life(item.controller, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(YOUR_UPKEEP, you_lose_one_life, "At the beginning of your upkeep, you lose 1 life."),
        ability(cost("{0}"), regenerate::enchanted_creature, "{0}: Regenerate enchanted creature."),
    ],
    enchant: Some(targets::CREATURE),
    ..oracle::BLESSING_OF_LEECHES
};
