use cantrip_api::*;
use cantrip_mechanics::{targets, threshold};
use cantrip_oracle as oracle;

/// "Kamahl's Sledge deals 4 damage to target creature. Threshold — If there are seven or more cards in your graveyard, instead
/// Kamahl's Sledge deals 4 damage to that creature and 4 damage to that creature's controller." (CR 120.3, 608.2c): one event of
/// damage to both, the controller read as the spell resolves. A creature no longer a legal target takes the whole spell with it
/// (CR 608.2b).
fn sledge(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let mut hits = vec![(item.object, Target::Object(creature), 4)];
    if threshold(g, item.controller) {
        hits.push((item.object, Target::Player(g.controller(creature)), 4));
    }
    g.damage_together(&hits);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], sledge), ..oracle::KAMAHLS_SLEDGE };
