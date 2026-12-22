use cantrip_api::*;
use cantrip_mechanics::{sunburst, targets};
use cantrip_oracle as oracle;

/// "Converge \u{2014} Gain control of target creature if its power is less than or equal to the number of colors of mana spent to cast
/// this spell" (CR 110.2, 601.2h, 608.2b): the power is read as the spell resolves, and the colors are those spent on it
/// (`sunburst::colors_spent`). Control is gained indefinitely.
fn gain_control_if_power_within_colors(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let x = sunburst::colors_spent(g, item.object);
    if g.chars(creature).power.is_some_and(|power| power <= x) {
        g.gain_control(item.object, creature, item.controller, Duration::Indefinite);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], gain_control_if_power_within_colors), ..oracle::EXERT_INFLUENCE };
