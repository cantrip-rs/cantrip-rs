use cantrip_api::*;
use cantrip_mechanics::triggers::YOUR_END_STEP;
use cantrip_mechanics::{effects, history};
use cantrip_oracle as oracle;

/// "put a +1/+1 counter on this creature and untap it." Both happen in one resolution, so the untap follows the counter. The
/// trigger's "if a creature died this turn" is an intervening "if" (CR 603.4): `.condition` checks it as the step begins and again
/// as the ability resolves, though a creature that died this turn cannot stop having died.
fn counter_and_untap(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::plus_one_counter_on_this(g, item)?;
    effects::untap_self(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOUR_END_STEP,
        counter_and_untap,
        "At the beginning of your end step, if a creature died this turn, put a +1/+1 counter on this creature and untap it.",
    )
    .condition(history::a_creature_died_this_turn)],
    ..oracle::SABERTOOTH_MAULER
};
