use cantrip_api::*;
use cantrip_mechanics::{choose, counter_unless_pays, targets};
use cantrip_oracle as oracle;

/// "Discard any number of cards. Counter target spell unless its controller pays {3} for each card discarded this way."
/// (CR 701.9, 118.12a, 118.5): discarded together as it resolves; the cost is {3} for each, asked even when it is {0}. An
/// illegal target and the spell doesn't resolve, so nothing is discarded (CR 608.2b).
fn discard_then_counter_unless_paid(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let hand: Vec<ObjectId> = g.state().zone(Zone::hand(item.controller)).to_vec();
    let cards = choose::any_number_of(g, item.controller, item.object, Purpose::Discard, "", hand.clone(), hand)?;
    let discarded = g.discard_together(&cards).len() as u32;
    g.end_sentence();
    counter_unless_pays(g, item, 0, generic(3 * discarded))?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::SPELL], discard_then_counter_unless_paid), ..oracle::RITES_OF_REFUSAL };
