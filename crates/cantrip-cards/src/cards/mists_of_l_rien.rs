use cantrip_api::*;
use cantrip_mechanics::{replicate, targets};
use cantrip_oracle as oracle;

/// Return target nonland permanent and each other nonland permanent with the same mana value as that permanent (CR 202.3) to
/// their owners' hands, together: the target first, then the battlefield in its order.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(target) = targets::object(g, item, 0) else { return Ok(()) };
    let value = g.mana_value(target);
    let mut returning = vec![target];
    for &id in g.state().battlefield() {
        if id != target && !g.chars(id).is(CardType::Land) && g.mana_value(id) == value {
            returning.push(id);
        }
    }
    g.return_to_hand(&returning);
    Ok(())
}

/// Replicated for {U} each time it is paid (CR 702.56a, 707.10c).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONLAND_PERMANENT], effect),
    kicker: multikicker(mana("{U}")),
    abilities: &[replicate::trigger("Replicate {U} (When you cast this spell, copy it for each time you paid its replicate cost. You may choose new targets for the copies.)")],
    ..oracle::MISTS_OF_L_RIEN
};
