use cantrip_api::*;
use cantrip_mechanics::{same_name, targets};
use cantrip_oracle as oracle;

/// "Exile target nonland permanent an opponent controls and all tokens that player controls with the same name as that permanent."
/// (CR 115.1, 201.2, 608.2b): the target, token or not, and every token its controller controls that shares a name with it, read as
/// they are now, exiled together. A target with no name, face down, shares it with nothing (CR 201.2a). An illegal target ends the
/// whole spell (the ruling).
fn legions(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(target) = targets::object(g, item, 0) else { return Ok(()) };
    let player = g.controller(target);
    let mut exiling = vec![target];
    for &id in g.state().battlefield() {
        if id != target && g.obj(id).token && g.controller(id) == player && same_name(g, target, id) {
            exiling.push(id);
        }
    }
    g.exile_all(&exiling);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONLAND_PERMANENT_AN_OPPONENT_CONTROLS], legions),
    ..oracle::LEGIONS_TO_ASHES
};
