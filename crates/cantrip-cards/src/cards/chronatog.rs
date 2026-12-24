use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "This creature gets +3/+3 until end of turn. You skip your next turn." Two sentences, followed in
/// order (CR 608.2c); the turn is skipped even if this creature has left the battlefield by then (CR 614.10).
fn gets_three_and_skips_your_next_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::this_gets::<3, 3>(g, item)?;
    g.end_sentence();
    effects::you_skip_your_next_turns::<1>(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{0}"), gets_three_and_skips_your_next_turn, "{0}: This creature gets +3/+3 until end of turn. You skip your next turn. Activate only once each turn.")
        .once_each_turn()],
    ..oracle::CHRONATOG
};
