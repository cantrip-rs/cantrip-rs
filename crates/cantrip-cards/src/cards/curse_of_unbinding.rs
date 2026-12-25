use cantrip_api::*;
use cantrip_mechanics::{library, targets, triggers};
use cantrip_oracle as oracle;

/// "That player reveals cards from the top of their library until they reveal a creature card. Put that card onto the battlefield
/// under your control. That player puts the rest of the revealed cards into their graveyard." (CR 701.20, 404.3): the revealed
/// creature enters under the Curse's controller, and whatever else was revealed goes to the enchanted player's graveyard. If the
/// library has no creature, every card of it is revealed and goes there.
fn reveal_creature_onto_battlefield_rest_to_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    let (found, rest) = library::reveal_until(g, player, &|q, card| q.chars(card).is(CardType::Creature));
    if let Some(creature) = found {
        g.put_onto_battlefield(creature, item.controller, false)?;
    }
    g.put_into_graveyard(&rest);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ENCHANTED_PLAYERS_UPKEEP,
        reveal_creature_onto_battlefield_rest_to_graveyard,
        "At the beginning of enchanted player's upkeep, that player reveals cards from the top of their library until they reveal a creature card. Put that card onto the battlefield under your control. That player puts the rest of the revealed cards into their graveyard.",
    )],
    enchant: Some(targets::PLAYER),
    ..oracle::CURSE_OF_UNBINDING
};
