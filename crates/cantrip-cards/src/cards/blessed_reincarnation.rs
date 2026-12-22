use cantrip_api::*;
use cantrip_mechanics::{effects, library, targets};
use cantrip_oracle as oracle;

/// "Exile target creature an opponent controls. That player reveals cards from the top of their library until a creature card is
/// revealed. The player puts that card onto the battlefield, then shuffles the rest into their library." The opponent is the
/// creature's controller as the spell resolves; nothing if the creature is no longer a legal target (CR 608.2b).
fn exile_and_reveal_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let opponent = g.controller(creature);
    effects::exile_first_target(g, item)?;
    let (found, _rest) = library::reveal_until(g, opponent, &|q, card| q.chars(card).is(CardType::Creature));
    if let Some(card) = found {
        g.put_onto_battlefield(card, opponent, false)?;
    }
    // The rest stay in the library, revealed, and it is shuffled (CR 701.24a).
    g.shuffle(opponent);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_AN_OPPONENT_CONTROLS], exile_and_reveal_a_creature),
    rebound: true,
    ..oracle::BLESSED_REINCARNATION
};
