use cantrip_api::*;
use cantrip_mechanics::attacking_creatures;
use cantrip_oracle as oracle;

/// "Draw a card for each attacking creature." (CR 121.1, 508.1, 608.2h): the attacking creatures are counted as the spell
/// resolves, whoever controls them.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let attackers = attacking_creatures(g) as u32;
    g.draw(item.controller, attackers);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::KEEP_WATCH };
