use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{exile_all_until_leaves, same_name, targets};
use cantrip_oracle as oracle;

/// "When this enchantment enters, exile target nonland permanent an opponent controls and all other nonland permanents
/// your opponents control with the same name as that permanent until this enchantment leaves the battlefield." (CR 603.1,
/// 610.3, 201.2): the target and every other nonland permanent sharing its name that an opponent controls are exiled
/// together. A target with no name, face down, shares it with nothing, itself included (CR 201.2a), and is exiled alone. A same-named permanent the ability's controller controls is not one of them. Nothing is exiled
/// if the target is gone as the ability resolves (CR 608.2b), or if this enchantment already left (CR 610.3b).
fn exile_same_name(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(target) = targets::object(g, item, 0) else { return Ok(()) };
    exile_all_until_leaves(g, item, |g, id| {
        id == target || (!g.chars(id).is(CardType::Land) && g.controller(id) != item.controller && same_name(g, target, id))
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        exile_same_name,
        "When this enchantment enters, exile target nonland permanent an opponent controls and all other nonland permanents your opponents control with the same name as that permanent until this enchantment leaves the battlefield.",
    )
    .targets(&[targets::NONLAND_PERMANENT_AN_OPPONENT_CONTROLS])],
    ..oracle::BANISHMENT
};
