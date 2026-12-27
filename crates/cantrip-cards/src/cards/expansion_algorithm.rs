use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Proliferate X times." (CR 701.34a): each proliferate is its own choice, from the counters on permanents and players as
/// it is made, so a counter one of them adds is one the next can choose. With an X of 0 nothing is proliferated.
fn proliferate_x_times(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    for _ in 0..item.x {
        effects::proliferate(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], proliferate_x_times),
    ..oracle::EXPANSION_ALGORITHM
};
