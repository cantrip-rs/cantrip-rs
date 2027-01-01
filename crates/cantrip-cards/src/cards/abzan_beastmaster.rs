use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Draw a card if you control the creature with the greatest toughness or tied for the greatest toughness." (CR 208.1,
/// 608.2c): judged as the ability resolves, among every creature on the battlefield; one card whatever the number tied.
fn draw_if_you_control_a_greatest_toughness_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures: Vec<(PlayerId, Option<i32>)> = g
        .state()
        .battlefield()
        .iter()
        .filter(|&&id| g.chars(id).is(CardType::Creature))
        .map(|&id| (g.controller(id), g.chars(id).toughness))
        .collect();
    let greatest = creatures.iter().map(|&(_, toughness)| toughness).max();
    if creatures.iter().any(|&(player, toughness)| player == item.controller && Some(toughness) == greatest) {
        effects::draw(g, item, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        draw_if_you_control_a_greatest_toughness_creature,
        "At the beginning of your upkeep, draw a card if you control the creature with the greatest toughness or tied for the greatest toughness.",
    )],
    ..oracle::ABZAN_BEASTMASTER
};
