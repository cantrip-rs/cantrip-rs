use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Draw cards equal to the greatest mana value among permanents you control." Counted as the spell resolves (CR 608.2h); with no
/// permanent, none is drawn (CR 202.3, 121.1).
fn draw_for_greatest_mana_value(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = g.permanents_of(item.controller).into_iter().map(|id| g.mana_value(id) as u32).max().unwrap_or(0);
    effects::draw(g, item, cards)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], draw_for_greatest_mana_value), ..oracle::RUSH_OF_KNOWLEDGE };
