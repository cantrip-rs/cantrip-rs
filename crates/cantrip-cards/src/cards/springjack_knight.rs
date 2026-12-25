use cantrip_api::*;
use cantrip_mechanics::{clash, effects, targets, triggers::THIS_ATTACKS};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, clash with an opponent. If you win, target creature gains double strike until end of turn" (CR 702.4,
/// 701.30). The target was chosen as the trigger went on the stack; nothing happens to it if it is no longer legal (CR 608.2b).
fn clash_then_double_strike(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if clash::with_an_opponent(g, item)?.won {
        effects::target_gains_double_strike(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        clash_then_double_strike,
        "Whenever this creature attacks, clash with an opponent. If you win, target creature gains double strike until end of turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::SPRINGJACK_KNIGHT
};
