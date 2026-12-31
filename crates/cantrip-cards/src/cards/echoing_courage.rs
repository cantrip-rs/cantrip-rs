use cantrip_api::*;
use cantrip_mechanics::{effects, same_name, targets};
use cantrip_oracle as oracle;

/// "Target creature and all other creatures with the same name as that creature get +2/+2 until end of turn." (CR 201.2a,
/// 611.2c): the target and each other creature with its name, whoever controls it, as this resolves; a nameless creature
/// shares its name with none. They get it together (CR 608.2c). A target turned illegal stops the whole spell (CR 608.2b).
fn courage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(target) = targets::object(g, item, 0) else { return Ok(()) };
    effects::pump_creatures_where(g, item.object, |q, id| id == target || same_name(q, target, id), 2, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], courage), ..oracle::ECHOING_COURAGE };
