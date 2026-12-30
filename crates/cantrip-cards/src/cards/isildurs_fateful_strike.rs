use cantrip_api::*;
use cantrip_mechanics::{choose, select, targets};
use cantrip_oracle as oracle;

/// "Destroy target creature. If its controller has more than four cards in hand, they exile cards from their hand equal to
/// the difference." (CR 701.8a, 608.2h): "its controller" is who controlled it, whoever owns it; the hand is counted after
/// the destruction, and whether or not it was destroyed. They choose the cards, which are exiled together.
fn destroy_then_trim_their_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let controller = g.controller(creature);
    g.destroy_all(&[creature]);
    g.end_sentence();
    let hand = g.hand_of(controller).to_vec();
    let extra = hand.len().saturating_sub(4) as u32;
    if extra > 0 {
        let chosen = choose::select(g, controller, item.object, Purpose::Exile, hand, select::cards(select::exactly(extra)))?;
        g.exile_all(&chosen);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], destroy_then_trim_their_hand), ..oracle::ISILDURS_FATEFUL_STRIKE };
