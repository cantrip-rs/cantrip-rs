use cantrip_api::*;
use cantrip_mechanics::history::put_into_graveyard_from_battlefield_this_turn;
use cantrip_oracle as oracle;

/// "Roll a d20 and add the number of creature cards in your graveyard that were put there from the battlefield this turn. 1—14 |
/// Return all creature cards in your graveyard that were put there from the battlefield this turn to your hand. 15+ | Return those
/// cards from your graveyard to the battlefield." (CR 706.2, 400.7).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let creatures: Vec<ObjectId> =
        put_into_graveyard_from_battlefield_this_turn(g, you).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    match g.roll_die_modified(you, 20, creatures.len() as i32).result {
        1..=14 => {
            g.return_to_hand(&creatures);
        }
        15.. => {
            let entering: Vec<(ObjectId, PlayerId)> = creatures.into_iter().map(|card| (card, you)).collect();
            g.put_all_onto_battlefield(&entering)?;
        }
        _ => {}
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::REVIVIFY };
