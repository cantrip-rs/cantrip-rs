use cantrip_api::*;
use cantrip_mechanics::{effects, monstrosity, protection, triggers};
use cantrip_oracle as oracle;

/// "When this creature becomes monstrous, it deals damage to each opponent equal to the number of cards in that player's hand."
/// (CR 120.3): each opponent is dealt the number of cards in that player's own hand, read as the trigger resolves, all dealt
/// together as one set of damage events.
fn damage_each_opponent_by_their_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    let hits: Vec<(ObjectId, Target, u32)> = opponents
        .into_iter()
        .map(|opponent| (item.object, Target::Player(opponent), effects::damage_for_cards_in_hand(&*g, opponent)))
        .collect();
    g.damage_together(&hits);
    Ok(())
}

const MONSTROSITY: &str = "{5}{R}{R}: Monstrosity 3. (If this creature isn't monstrous, put three +1/+1 counters on it and it becomes monstrous.)";
const TRIGGER: &str = "When this creature becomes monstrous, it deals damage to each opponent equal to the number of cards in that player's hand.";

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{5}{R}{R}"), monstrosity::monstrosity_of_this::<3>, MONSTROSITY),
        triggered(triggers::THIS_BECOMES_MONSTROUS, damage_each_opponent_by_their_hand, TRIGGER),
    ],
    statics: &[protection::from::<{ Color::White as u8 }>("Protection from white")],
    ..oracle::STORMBREATH_DRAGON
};
