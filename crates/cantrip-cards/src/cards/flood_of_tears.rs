use cantrip_api::*;
use cantrip_mechanics::{effects, hand, targets};
use cantrip_oracle as oracle;

/// "Return all nonland permanents to their owners' hands. If you return four or more nontoken permanents you control this way,
/// you may put a permanent card from your hand onto the battlefield." (CR 400.3, 101.4, 608.2c): all returned together. The
/// permanents counted are those the caster controlled as they left, wherever each ended up - a commander put into the command
/// zone among them (the ruling, 2019-07-12) - and the card put onto the battlefield may be one just returned (its ruling).
fn flood(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let nonland: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| !g.chars(id).is(CardType::Land)).collect();
    let yours: Vec<ObjectId> = nonland.iter().copied().filter(|&id| g.controller(id) == you && !g.obj(id).token).collect();
    let returned = effects::moved_this_way(g, &nonland, |g| {
        g.return_to_hand(&nonland);
    });
    if yours.iter().filter(|&id| returned.contains(id)).count() >= 4 {
        g.end_sentence();
        hand::may_put_onto_battlefield(g, you, item.object, targets::is_permanent_card)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], flood), ..oracle::FLOOD_OF_TEARS };
