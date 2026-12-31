use cantrip_api::*;
use cantrip_mechanics::{library, targets};
use cantrip_oracle as oracle;

/// "The controller of target artifact sacrifices it, then reveals cards from the top of their library until they reveal an artifact
/// card. That player puts that card onto the battlefield, then shuffles all other cards revealed this way into their library."
/// (CR 701.21a, 701.20a, 701.24a): the rest is done though the sacrifice could not be, and the library is shuffled whatever was
/// revealed (the rulings). "That player puts": they, not the caster, are who puts the card onto the battlefield (CR 608.2c).
fn shape_anew(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(artifact) = targets::object(g, item, 0) else { return Ok(()) };
    let player = g.controller(artifact);
    g.sacrifice(player, &[artifact]);
    g.end_sentence();
    let (found, _rest) = library::reveal_until(g, player, &|q, card| q.chars(card).is(CardType::Artifact));
    if let Some(card) = found {
        g.put_onto_battlefield_by(card, player, false, player)?;
    }
    g.end_sentence();
    g.shuffle(player);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::ARTIFACT], shape_anew), ..oracle::SHAPE_ANEW };
