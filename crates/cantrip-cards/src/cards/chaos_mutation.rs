use cantrip_api::*;
use cantrip_mechanics::{library, select, targets};
use cantrip_oracle as oracle;

/// "Any number of target creatures controlled by different players" (CR 115.1d, 601.2c; the ruling).
const ANY_CREATURES_OF_DIFFERENT_PLAYERS: TargetSpec =
    TargetSpec { min: 0, max: TargetSpec::ANY_NUMBER, ..targets::CREATURE }.together(select::CONTROLLED_BY_DIFFERENT_PLAYERS);

/// "Exile [them]. For each creature exiled this way, its controller reveals cards from the top of their library until they
/// reveal a creature card, puts that card onto the battlefield, then puts the rest on the bottom of their library in a random
/// order." (CR 608.2b, 608.2c, 608.2h, 701.20a, 401.4): the targets still legal are exiled together; then the players do it one
/// at a time, from the active player in turn order (CR 101.4). A creature not exiled replaces nothing.
fn mutate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = targets::legal_objects(g, item);
    let controllers: Vec<PlayerId> = creatures.iter().map(|&creature| g.controller(creature)).collect();
    g.exile_all(&creatures);
    let exiled: Vec<PlayerId> = creatures
        .iter()
        .zip(controllers)
        .filter(|&(&creature, _)| g.became_all(creature).iter().any(|&card| g.obj(card).zone.is(ZoneKind::Exile)))
        .map(|(_, controller)| controller)
        .collect();
    let players: Vec<PlayerId> = g.state().apnap().filter(|player| exiled.contains(player)).collect();
    for player in players {
        g.end_sentence();
        let (found, rest) = library::reveal_until(g, player, &|q, card| q.chars(card).is(CardType::Creature));
        g.end_sentence();
        if let Some(card) = found {
            g.put_onto_battlefield_by(card, player, false, player)?;
        }
        g.end_sentence();
        library::rest_to_bottom_in_random_order(g, player, &rest);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[ANY_CREATURES_OF_DIFFERENT_PLAYERS], mutate), ..oracle::CHAOS_MUTATION };
