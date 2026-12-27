use cantrip_api::*;
use cantrip_mechanics::{effects, regenerate, targets, triggers::YOUR_UPKEEP};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(YOUR_UPKEEP, effects::you_lose_life::<1>, "At the beginning of your upkeep, you lose 1 life."),
        ability(cost("{0}"), regenerate::enchanted_creature, "{0}: Regenerate enchanted creature."),
    ],
    enchant: Some(targets::CREATURE),
    ..oracle::BLESSING_OF_LEECHES
};
