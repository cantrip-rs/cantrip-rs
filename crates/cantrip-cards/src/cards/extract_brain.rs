use cantrip_api::*;
use cantrip_mechanics::{choose, select, targets};
use cantrip_oracle as oracle;

/// "Target opponent chooses X cards from their hand. Look at those cards. You may cast a spell from among them without paying its mana
/// cost." (CR 608.2c, 608.2g, 118.9): all of the hand if it holds fewer (CR 609.3); only you see them, and one not cast stays there.
fn extract(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let hand: Vec<ObjectId> = g.state().zone(Zone::hand(opponent)).to_vec();
    let chosen = choose::select(g, opponent, item.object, Purpose::Choose, hand, select::cards(select::exactly(item.x)))?;
    g.end_sentence();
    g.look_at(you, &chosen);
    g.end_sentence();
    choose::cast_up_to_free(g, you, item.object, &chosen, 1)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::OPPONENT], extract), ..oracle::EXTRACT_BRAIN };
