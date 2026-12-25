use cantrip_api::*;
use cantrip_mechanics::populate;
use cantrip_oracle as oracle;

/// "Populate X times." (CR 701.36a): each populate is its own choice, from the creature tokens the spell's controller controls as it is
/// made, so a token made by one is one the next can copy. With an X of 0 nothing is made.
fn populate_x_times(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    for _ in 0..item.x {
        populate::populate(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], populate_x_times),
    ..oracle::FULL_FLOWERING
};
