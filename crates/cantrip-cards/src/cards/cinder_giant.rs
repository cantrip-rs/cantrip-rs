use cantrip_api::*;
use cantrip_mechanics::triggers::YOUR_UPKEEP;
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, this creature deals 2 damage to each other creature you control" (CR 603.2, 120.3): one damage
/// event for each other creature its controller controls on the battlefield as the trigger resolves, all dealt together; this
/// creature is not among them.
fn two_to_each_other_creature_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let hits: Vec<(ObjectId, Target, u32)> = g
        .permanents_of(you)
        .into_iter()
        .filter(|&id| id != item.object && g.chars(id).is(CardType::Creature))
        .map(|id| (item.object, Target::Object(id), 2))
        .collect();
    g.damage_together(&hits);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOUR_UPKEEP,
        two_to_each_other_creature_you_control,
        "At the beginning of your upkeep, this creature deals 2 damage to each other creature you control.",
    )],
    ..oracle::CINDER_GIANT
};
