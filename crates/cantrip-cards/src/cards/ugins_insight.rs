use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Scry X, where X is the greatest mana value among permanents you control, then draw three cards." (CR 701.22, 608.2h): X is
/// read as this resolves; with no permanents, or none above 0, there is no scry at all.
fn scry_greatest_mana_value_then_draw_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = g.permanents_of(item.controller).into_iter().map(|id| g.mana_value(id)).max().unwrap_or(0);
    effects::scry(g, item, x as usize)?;
    g.end_sentence();
    effects::draw(g, item, 3)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], scry_greatest_mana_value_then_draw_three), ..oracle::UGINS_INSIGHT };
