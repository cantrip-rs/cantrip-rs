use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "At the beginning of your end step, you gain 3 life if this creature is untapped. Otherwise, each opponent loses 3 life."
/// (CR 603.2, 608.2c, 119.3): whether this creature is untapped is judged as the ability resolves (CR 608.2h), so the
/// controller gains 3 life when it is untapped and each opponent still in the game loses 3 life when it is tapped.
fn gain_three_if_this_is_untapped_otherwise_each_opponent_loses_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.obj(item.object).tapped {
        g.each_opponent_loses_life(item.controller, 3);
    } else {
        g.gain_life(item.controller, 3);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        gain_three_if_this_is_untapped_otherwise_each_opponent_loses_three,
        "At the beginning of your end step, you gain 3 life if this creature is untapped. Otherwise, each opponent loses 3 life.",
    )],
    ..oracle::SPHINX_SOVEREIGN
};
