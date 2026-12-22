use cantrip_api::*;
use cantrip_mechanics::{library, targets};
use cantrip_oracle as oracle;

/// "Target permanent's controller sacrifices it" (CR 701.21a). "If the player does, they reveal cards from the top of their
/// library until they reveal a permanent card that shares a card type with the sacrificed permanent, put that card onto the
/// battlefield, then shuffle" (CR 701.20a, 701.24a): the types are those it had right before it was sacrificed (the ruling), and
/// a permanent that can't be sacrificed reveals nothing. With no such card the whole library is revealed, and shuffled.
fn sacrifice_and_reveal_another(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    let player = g.controller(permanent);
    let types = g.chars(permanent).types;
    if g.sacrifice(player, &[permanent]).is_empty() {
        return Ok(());
    }
    let (found, _) = library::reveal_until(g, player, &|q, card| {
        let chars = q.chars(card);
        targets::is_permanent_card(&chars) && types.iter().any(|t| chars.is(t))
    });
    if let Some(card) = found {
        g.put_onto_battlefield_by(card, player, false, player)?;
    }
    g.shuffle(player);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PERMANENT], sacrifice_and_reveal_another),
    splice: Some(Splice::onto_arcane(cost("{2}{U}{U}"))),
    ..oracle::REWEAVE
};
