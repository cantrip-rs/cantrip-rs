//! "Target opponent chooses a card in your graveyard. You may pay [a cost]. If you do, repeat this process except that opponent
//! can't choose a card already chosen for [this spell]. Then put the last chosen card into your hand": Forgotten Lore and
//! Shrouded Lore.

use cantrip_api::*;

use crate::{choose, select};

static PAY_AGAIN: Question = Question::new("Pay", "pay {cost}?", "", "Pay {cost}", "Decline");

/// The whole spell, `again` the cost of each repeat (CR 608.2c, 118.12). Only cards are chosen, never a token or a copy of a card on
/// its way out of the graveyard (CR 108.2b). A round with no card left to choose changes nothing: the last chosen card is still
/// the last one that was, and it is returned if it is still where it was chosen (CR 400.7).
pub fn target_opponent_chooses_a_card_to_return(g: &mut dyn Game, item: &StackItem, again: Cost) -> Result<(), Suspend> {
    let Some(opponent) = g.state().target(item, 0).player() else { return Ok(()) };
    let mut chosen: Vec<ObjectId> = Vec::new();
    loop {
        let candidates: Vec<ObjectId> = g
            .state()
            .zone(Zone::graveyard(item.controller))
            .iter()
            .rev()
            .copied()
            .filter(|&id| !g.state().obj(id).token && !g.state().obj(id).card_copy && !chosen.contains(&id))
            .collect();
        let one = select::Selection::of(select::Count::Exactly(1), &[]).called("card");
        chosen.extend(choose::select(g, opponent, item.object, Purpose::Choose, candidates, one)?);
        g.end_sentence();
        let repeat = g.may_pay(g.item_asker(item, item.controller), item.object, again, &PAY_AGAIN)?;
        g.end_sentence();
        if !repeat {
            break;
        }
    }
    let last: Vec<ObjectId> = chosen.last().copied().into_iter().collect();
    g.return_to_hand(&last);
    Ok(())
}
