use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics::you_control_a, targets};
use cantrip_oracle as oracle;

/// "Target creature gets -4/-0 until end of turn. If you control a Wizard, draw a card." (CR 611.2a, 121.1): the creature is the
/// spell's only target; if it is no longer a legal target the spell does not resolve, so nothing is drawn (CR 608.2b). Otherwise the -4/-0
/// happens, and the Wizard is looked for as the spell resolves (CR 608.2c), any permanent the controller controls with that subtype.
fn shrink_power_then_draw_with_a_wizard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_creature_gets::<-4, 0>(g, item)?;
    g.end_sentence();
    if you_control_a::<{ lands::sub(Subtype::Wizard) }>(g, &g.item_asker(item, item.controller)) {
        g.draw(item.controller, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], shrink_power_then_draw_with_a_wizard), ..oracle::CHILLING_TRAP };
