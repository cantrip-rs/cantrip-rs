use cantrip_api::*;
use cantrip_mechanics::{library, targets};
use cantrip_oracle as oracle;

/// "Destroy target creature. It can't be regenerated. Its controller reveals cards from the top of their library until they reveal
/// a creature card. The player puts that card onto the battlefield, then shuffles all other cards revealed this way into their
/// library." (CR 701.8a, 701.19c, 701.20a, 701.24a): the rest happens whether or not it was destroyed (indestructible), and the
/// library is shuffled even with no creature card in it (the rulings). The controller is read before the creature leaves.
fn polymorph(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let player = g.controller(creature);
    g.destroy_no_regen(creature);
    g.end_sentence();
    let (found, _rest) = library::reveal_until(g, player, &|q, card| q.chars(card).is(CardType::Creature));
    if let Some(card) = found {
        g.put_onto_battlefield_by(card, player, false, player)?;
    }
    g.end_sentence();
    g.shuffle(player);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], polymorph), ..oracle::POLYMORPH };
