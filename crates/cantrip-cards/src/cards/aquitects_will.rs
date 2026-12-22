use cantrip_api::*;
use cantrip_mechanics::{lands, statics::you_control_a, targets};
use cantrip_oracle as oracle;

/// "Put a flood counter on target land. That land is an Island in addition to its other types for as long as it has a flood counter on
/// it" (`lands::flood_target_land`). "If you control a Merfolk, draw a card" (CR 121.1): any permanent with the subtype, a kindred one
/// included (CR 308.2), looked for as this resolves; the spell itself is no permanent. If its only target became illegal the spell
/// does nothing (CR 608.2b), and this is not reached.
fn flood_then_draw_with_a_merfolk(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    lands::flood_target_land(g, item)?;
    if you_control_a::<{ lands::sub(Subtype::Merfolk) }>(g, &g.item_asker(item, item.controller)) {
        g.draw(item.controller, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::LAND], flood_then_draw_with_a_merfolk), ..oracle::AQUITECTS_WILL };
