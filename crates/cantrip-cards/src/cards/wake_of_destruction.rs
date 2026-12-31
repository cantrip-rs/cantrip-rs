use cantrip_api::*;
use cantrip_mechanics::{same_name, targets};
use cantrip_oracle as oracle;

/// "Destroy target land and all other lands with the same name as that land." (CR 115.1, 701.8a, 201.2a): the target and every other
/// land that shares a name with it as the spell resolves, whoever controls them, go at once. A land type is not a name.
fn destroy_target_and_its_namesakes(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(target) = targets::object(g, item, 0) else { return Ok(()) };
    let mut doomed = vec![target];
    for &id in g.state().battlefield() {
        if id != target && g.chars(id).is(CardType::Land) && same_name(g, target, id) {
            doomed.push(id);
        }
    }
    g.destroy_all(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::LAND], destroy_target_and_its_namesakes),
    ..oracle::WAKE_OF_DESTRUCTION
};
