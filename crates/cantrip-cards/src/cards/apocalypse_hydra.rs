use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "This creature enters with X +1/+1 counters on it. If X is 5 or more, it enters with an additional X +1/+1 counters on it."
/// (CR 614.1c, 107.3m): the X chosen, not the mana spent (ruling), and one entry with all of them.
fn enters(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    effects::enters_with_x_counters::<{ CounterKind::PlusOne as usize }>(g, entering)?;
    if entering.x >= 5 {
        effects::enters_with_x_counters::<{ CounterKind::PlusOne as usize }>(g, entering)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(enters),
    abilities: &[ability(
        cost("{1}{R}").and(remove_counters(CounterKind::PlusOne, 1)),
        effects::damage_first_target::<1>,
        "{1}{R}, Remove a +1/+1 counter from this creature: It deals 1 damage to any target.",
    )
    .targets(&[targets::ANY])],
    ..oracle::APOCALYPSE_HYDRA
};
