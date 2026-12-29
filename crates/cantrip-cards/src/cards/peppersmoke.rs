use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics::you_control_a, targets};
use cantrip_oracle as oracle;

/// "Target creature gets -1/-1 until end of turn. If you control a Faerie, draw a card." (CR 611.2a, 121.1): the creature is the
/// spell's only target; if it is no longer a legal target the spell does not resolve, so nothing is drawn (CR 608.2b). Otherwise the -1/-1
/// happens, and the Faerie is looked for as the spell resolves (CR 608.2c), any permanent the controller controls with that subtype.
fn shrink_then_draw_with_a_faerie(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_creature_gets::<-1, -1>(g, item)?;
    g.end_sentence();
    if you_control_a::<{ lands::sub(Subtype::Faerie) }>(g, &g.item_asker(item, item.controller)) {
        g.draw(item.controller, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], shrink_then_draw_with_a_faerie), ..oracle::PEPPERSMOKE };
