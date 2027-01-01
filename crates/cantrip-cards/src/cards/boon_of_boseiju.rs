use cantrip_api::*;
use cantrip_mechanics::{pump, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +X/+X until end of turn, where X is the greatest mana value among permanents you control. Untap it."
/// (CR 608.2h, 701.26b): the permanents are read as the spell resolves, and a permanent with {X} in its cost counts X as 0.
fn boon(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let x = g.permanents_of(item.controller).into_iter().map(|id| g.mana_value(id)).max().unwrap_or(0) as i32;
    pump(g, item.object, creature, x, x);
    g.end_sentence();
    g.untap(creature);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], boon), ..oracle::BOON_OF_BOSEIJU };
