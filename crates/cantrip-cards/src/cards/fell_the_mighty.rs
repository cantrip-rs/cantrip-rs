use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy all creatures with power greater than target creature's power." The target's power is read as the spell resolves
/// (CR 608.2h), and every creature on the battlefield, whoever controls it, whose power is strictly greater is destroyed at once
/// (CR 701.8a, 101.4); the target itself and creatures of equal power are not. If the target is no longer legal the spell does not
/// resolve and destroys nothing (CR 608.2b).
fn destroy_creatures_with_greater_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(target) = targets::object(g, item, 0) else { return Ok(()) };
    let power = g.chars(target).power;
    let doomed: Vec<ObjectId> = effects::creatures_on_the_battlefield(g).into_iter().filter(|&id| g.chars(id).power > power).collect();
    g.destroy_all(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], destroy_creatures_with_greater_power), ..oracle::FELL_THE_MIGHTY };
