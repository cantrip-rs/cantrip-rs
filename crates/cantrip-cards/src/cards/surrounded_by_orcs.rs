use cantrip_api::*;
use cantrip_mechanics::amass::amass_army;
use cantrip_mechanics::{targets, tokens};
use cantrip_oracle as oracle;

/// "Amass Orcs 3, then target player mills X cards, where X is the amassed Army's power." (CR 701.47c, 701.17a): the power after the
/// counters. With its only target illegal the spell doesn't resolve, so nothing is amassed (CR 608.2b).
fn amass_then_mill_by_its_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let army = amass_army(g, item.controller, item.object, &tokens::ORC_ARMY, Subtype::Orc, 3)?;
    let power = army.map_or(0, |army| targets::power_or_last_known(g, army));
    g.mill(player, power.max(0) as u32);
    Ok(())
}

pub static EXTRA: &[&CardDef] = &[&tokens::ORC_ARMY];

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], amass_then_mill_by_its_power),
    ..oracle::SURROUNDED_BY_ORCS
};
