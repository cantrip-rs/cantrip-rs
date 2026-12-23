use cantrip_api::*;
use cantrip_mechanics::{library, the_ring};
use cantrip_oracle as oracle;

/// "The Ring tempts you. Then reveal cards from the top of your library until you reveal X land cards, where X is the number of
/// legendary creatures you control. Put those land cards onto the battlefield tapped and the rest on the bottom of your library in a
/// random order." (CR 701.54, 701.20, 401.4): the Ring tempts first, so a creature that became the Ring-bearer is legendary
/// and is counted. X is counted as the spell resolves; with no legendary creature X is 0 and nothing is revealed. The reveal stops at
/// the Xth land card (the whole library if it holds fewer), every land revealed enters tapped under your control, and the other
/// revealed cards go to the bottom in a random order.
fn the_ring_tempts_you_then_lands_for_each_legend(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    the_ring::the_ring_tempts_you(g, item)?;
    let x = g
        .permanents_of(you)
        .into_iter()
        .filter(|&id| {
            let c = g.chars(id);
            c.is(CardType::Creature) && c.supertypes.legendary
        })
        .count();
    let (lands, rest) = library::reveal_until_n(g, you, x, &|q, card| q.chars(card).is(CardType::Land));
    if !lands.is_empty() {
        g.put_all_onto_battlefield_as(&lands.iter().map(|&card| (card, you, true)).collect::<Vec<_>>())?;
    }
    library::rest_to_bottom_in_random_order(g, you, &rest);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], the_ring_tempts_you_then_lands_for_each_legend), ..oracle::THE_RING_GOES_SOUTH };
