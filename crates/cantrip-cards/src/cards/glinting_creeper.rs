use cantrip_api::*;
use cantrip_mechanics::{combat, sunburst};
use cantrip_oracle as oracle;

/// Converge (CR 207.2c): "This creature enters with two +1/+1 counters on it for each color of mana spent to cast it" (CR 614.1c,
/// 122.6). Only the number of colors counts (`sunburst::colors_spent`), so one color spent five times gives two. A copy was not cast.
fn enters_with_two_counters_for_each_color_spent(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    let colors = sunburst::colors_spent(g, entering.object);
    entering.counters[CounterKind::PlusOne as usize] += 2 * colors;
    Ok(())
}

/// "This creature can't be blocked by creatures with power 2 or less." (CR 509.1b): the standing rule `combat::power_two_or_less_cant_block`.
pub static CARD: CardDef = CardDef {
    enters: Some(enters_with_two_counters_for_each_color_spent),
    block_rules: &[combat::power_two_or_less_cant_block],
    ..oracle::GLINTING_CREEPER
};
