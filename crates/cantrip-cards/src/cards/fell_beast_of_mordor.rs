use cantrip_api::*;
use cantrip_mechanics::{devour, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Devour 1" (CR 702.82a) and "Whenever this creature enters or attacks, target opponent loses X life and you gain X life, where X
/// is the number of +1/+1 counters on it." Flying comes from the Oracle build. One trigger for both events (CR 603.2, `THIS_ENTERS_OR_ATTACKS`).
pub static CARD: CardDef = CardDef {
    enters: Some(devour::creatures::<1>),
    abilities: &[triggered(
        triggers::THIS_ENTERS_OR_ATTACKS,
        opponent_loses_its_counters_and_you_gain_them,
        "Whenever this creature enters or attacks, target opponent loses X life and you gain X life, where X is the number of +1/+1 counters on it.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::FELL_BEAST_OF_MORDOR
};

fn opponent_loses_its_counters_and_you_gain_them(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = g.state().obj(item.object).counters(CounterKind::PlusOne).max(0);
    if let Some(opponent) = targets::player(g, item, 0) {
        g.lose_life(opponent, x);
        effects::gain_life(g, item, x)?;
    }
    Ok(())
}
