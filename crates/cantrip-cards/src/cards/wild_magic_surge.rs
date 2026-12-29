use cantrip_api::*;
use cantrip_mechanics::{library, select, targets};
use cantrip_oracle as oracle;

/// "Destroy target permanent an opponent controls. Its controller reveals cards from the top of their library until they
/// reveal a permanent card that shares a card type with that permanent. They put that card onto the battlefield and the rest
/// on the bottom of their library in a random order." (CR 701.8a, 701.20a, 608.2h, 205.2a, 401.4). Whether or not it was
/// destroyed, its controller reveals; the types are those it has, or last had, on the battlefield. With no such card the
/// whole library is revealed and put back on the bottom.
fn surge(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    let player = g.controller(permanent);
    g.destroy_all(&[permanent]);
    g.end_sentence();
    let shares = |q: &dyn Query, card: ObjectId| {
        targets::is_permanent_card(&q.chars(card)) && select::objects_share_a_card_type(q, &[permanent, card])
    };
    let (found, rest) = library::reveal_until(g, player, &shares);
    g.end_sentence();
    if let Some(card) = found {
        g.put_onto_battlefield_by(card, player, false, player)?;
    }
    library::rest_to_bottom_in_random_order(g, player, &rest);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PERMANENT_AN_OPPONENT_CONTROLS], surge), ..oracle::WILD_MAGIC_SURGE };
