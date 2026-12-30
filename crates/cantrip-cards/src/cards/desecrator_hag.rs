use cantrip_api::*;
use cantrip_mechanics::{choose, triggers};
use cantrip_oracle as oracle;

/// "Return to your hand the creature card in your graveyard with the greatest power. If two or more cards are tied for greatest
/// power, you choose one of them." (CR 608.2d): nothing is targeted, and which card it is is settled as the ability resolves. A
/// power set by a characteristic-defining ability counts, since that works in a graveyard too (CR 604.3).
fn return_the_greatest(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let graveyard: Vec<ObjectId> = g.state().graveyard_cards(you).collect();
    let creatures: Vec<(ObjectId, i32)> = graveyard.iter().filter(|&&id| g.chars(id).is(CardType::Creature)).map(|&id| (id, g.chars(id).power.unwrap_or(0))).collect();
    let greatest = creatures.iter().map(|&(_, power)| power).max();
    let tied: Vec<ObjectId> = creatures.iter().filter(|&&(_, power)| Some(power) == greatest).map(|&(id, _)| id).collect();
    let chosen = choose::cards_from_kind(g, you, item.object, Purpose::ReturnToHand, "creature", graveyard, tied, 1, false)?;
    g.return_to_hand(&chosen);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        return_the_greatest,
        "When this creature enters, return to your hand the creature card in your graveyard with the greatest power. If two or more cards are tied for greatest power, you choose one of them.",
    )],
    ..oracle::DESECRATOR_HAG
};
