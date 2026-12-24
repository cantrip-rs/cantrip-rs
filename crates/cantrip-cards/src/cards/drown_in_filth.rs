use cantrip_api::*;
use cantrip_mechanics::{pump, targets};
use cantrip_oracle as oracle;

/// "Choose target creature. Mill four cards, then that creature gets -1/-1 until end of turn for each land card in your
/// graveyard." (CR 701.17a, 107.3a): with its only target gone the spell does nothing, so nothing is milled (CR 608.2b).
/// The lands are counted after the mill, in the graveyard of the controller.
fn mill_four_then_creature_gets_minus_one_for_each_land_in_your_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.mill(item.controller, 4);
    let graveyard: Vec<ObjectId> = g.state().graveyard_cards(item.controller).collect();
    let lands = graveyard.into_iter().filter(|&card| g.chars(card).is(CardType::Land)).count() as i32;
    pump(g, item.object, creature, -lands, -lands);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], mill_four_then_creature_gets_minus_one_for_each_land_in_your_graveyard),
    ..oracle::DROWN_IN_FILTH
};
