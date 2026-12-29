use cantrip_api::*;
use cantrip_mechanics::{graveyards, library};
use cantrip_oracle as oracle;

/// "Exile all creature cards from all graveyards. You gain 1 life for each card exiled this way." (CR 406.2, 608.2c, 119.3): every
/// creature card in every graveyard leaves in one move, and each that reached exile counts.
fn exile_all_creature_cards_and_gain_one_for_each(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> = graveyards::creature_cards_in_graveyards(g).collect();
    let exiled = g.exile_all(&creatures);
    g.end_sentence();
    let count = library::still_exiled(g, &exiled).len() as i32;
    g.gain_life(item.controller, count);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], exile_all_creature_cards_and_gain_one_for_each), ..oracle::HONOR_THE_FALLEN };
