use cantrip_api::*;
use cantrip_mechanics::copy;
use cantrip_oracle as oracle;

/// "Target activated or triggered ability you control from another legendary source that's not a commander" (CR 115.1, 113.7a, 903.3):
/// the source as it is, wherever it is, or as it last was; a mana ability is never on the stack (CR 605.3b).
fn your_ability_from_another_legendary_noncommander(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let Target::Ability(serial) = t else { return false };
    q.state().stack.iter().any(|i| {
        i.kind != StackKind::Spell
            && i.serial == serial
            && i.controller == asker.controller
            && i.object != asker.source
            && q.chars(i.object).supertypes.legendary
            && !q.obj(i.object).commander
    })
}

/// Haste is a core keyword read from its characteristics.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}, {T}"),
        copy::copy_target_ability,
        "{1}, {T}: Copy target activated or triggered ability you control from another legendary source that's not a commander. You may choose new targets for the copy. (Mana abilities can't be targeted.)",
    )
    .targets(&[target(your_ability_from_another_legendary_noncommander)])],
    ..oracle::THE_PEREGRINE_DYNAMO
};
