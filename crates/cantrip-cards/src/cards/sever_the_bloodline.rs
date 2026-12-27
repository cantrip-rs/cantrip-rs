use cantrip_api::*;
use cantrip_mechanics::{flashback, same_name, targets};
use cantrip_oracle as oracle;

/// "Exile target creature and all other creatures with the same name as that creature." (CR 201.2a): the target, nameless
/// or not, and each other creature on the battlefield that has its name, all exiled together.
fn exile_it_and_same_name(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(target) = targets::object(g, item, 0) else { return Ok(()) };
    let exiled: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| id == target || g.chars(id).is(CardType::Creature) && same_name(g, target, id))
        .collect();
    g.exile_all(&exiled);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], exile_it_and_same_name),
    ways: &[flashback::way(cost("{5}{B}{B}"), "Flashback {5}{B}{B}")],
    ..oracle::SEVER_THE_BLOODLINE
};
