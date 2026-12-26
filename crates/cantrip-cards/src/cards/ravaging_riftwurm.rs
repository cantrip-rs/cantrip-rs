use cantrip_api::*;
use cantrip_mechanics::vanishing;
use cantrip_oracle as oracle;

/// "Vanishing 2" (CR 702.63a) and, "if this creature was kicked, it enters with three additional time counters on it" (CR 702.33d,
/// 614.1c): it was kicked at most once (a single kicker), and an object put onto the battlefield without being cast was never
/// kicked and enters with its vanishing counters alone.
fn enters_with_vanishing_two_and_three_more_if_kicked(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    vanishing::enters::<2>(g, entering)?;
    if g.obj(entering.object).kicked > 0 {
        entering.counters[CounterKind::Time as usize] += 3;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{4}")),
    enters: Some(enters_with_vanishing_two_and_three_more_if_kicked),
    abilities: &[vanishing::UPKEEP, vanishing::LAST_REMOVED],
    ..oracle::RAVAGING_RIFTWURM
};
