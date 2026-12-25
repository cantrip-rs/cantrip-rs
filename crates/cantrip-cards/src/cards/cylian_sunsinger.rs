use cantrip_api::*;
use cantrip_mechanics::{effects, same_name};
use cantrip_oracle as oracle;

/// "This creature and each other creature with the same name as it get +3/+3 until end of turn" (CR 201.2, 611.2c): every such
/// creature on the battlefield as it resolves, whoever controls it. If this one has left, its name is read as it last was (CR
/// 608.2h), and the others still get it.
fn this_and_its_namesakes_get(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let this = item.object;
    effects::pump_creatures_where(g, this, |q, id| id == this || same_name(q, this, id), 3, 3);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{R}{G}{W}"),
        this_and_its_namesakes_get,
        "{R}{G}{W}: This creature and each other creature with the same name as it get +3/+3 until end of turn.",
    )],
    ..oracle::CYLIAN_SUNSINGER
};
