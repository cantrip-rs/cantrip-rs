use cantrip_api::*;
use cantrip_mechanics::{effects, lands};
use cantrip_oracle as oracle;

/// "You win the game if you control a land of each basic land type and a creature of each color." Both parts are checked as
/// it resolves, and nothing happens unless both are true then. A land counts for each basic land type it
/// has and a creature for each of its colors; only what the controller controls counts.
fn you_win_with_a_land_of_each_type_and_a_creature_of_each_color(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let me = item.controller;
    let q: &dyn Query = &*g;
    let every_land_type = lands::BASIC_LAND_TYPES.iter().all(|&land_type| lands::controls_land_type(q, me, land_type));
    let creatures: Vec<ObjectId> = q.permanents_of(me).into_iter().filter(|&id| q.chars(id).is(CardType::Creature)).collect();
    let every_color = Color::ALL.iter().all(|&color| creatures.iter().any(|&id| q.chars(id).colors.has(color)));
    if every_land_type && every_color {
        effects::you_win_the_game(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], you_win_with_a_land_of_each_type_and_a_creature_of_each_color), ..oracle::COALITION_VICTORY };
