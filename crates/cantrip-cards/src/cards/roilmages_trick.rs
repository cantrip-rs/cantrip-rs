use cantrip_api::*;
use cantrip_mechanics::{effects, sunburst};
use cantrip_oracle as oracle;

/// Converge: "Creatures your opponents control get -X/-0 until end of turn, where X is the number of colors of mana spent to cast
/// this spell" (CR 611.2c, 608.2c, 613.4c): X is the colors spent (`sunburst::colors_spent`), so a copy gets -0/-0. The creatures are
/// those your opponents control as it resolves (`pump_creatures_your_opponents_control`).
///
/// "Draw a card." (CR 121.1): after the pump.
fn pump_opponents_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = sunburst::colors_spent(g, item.object);
    effects::pump_creatures_your_opponents_control(g, item, -x, 0);
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], pump_opponents_then_draw), ..oracle::ROILMAGES_TRICK };
