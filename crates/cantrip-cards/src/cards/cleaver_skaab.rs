use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Another Zombie" (CR 109.1, 205.3m): a permanent with the subtype, a creature or not, read through this card's words (CR 612.2).
fn another_zombie(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    id != asker.source && q.chars(id).has_subtype(q.words(asker.source).subtype(Subtype::Zombie))
}

/// "Create two tokens that are copies of the sacrificed creature" (CR 608.2h, 707.2): as it last existed on the battlefield.
fn copy_the_sacrificed_creature_twice(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(zombie) = g.history().ability_cost_objects(item.serial, CostPart(1)).next() else { return Ok(()) };
    let values = g.copiable_values(zombie);
    g.create_token_copies_of(values, item.controller, 2)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}").and(TAP).and(sacrifice(1, another_zombie)),
        copy_the_sacrificed_creature_twice,
        "{3}, {T}, Sacrifice another Zombie: Create two tokens that are copies of the sacrificed creature.",
    )],
    ..oracle::CLEAVER_SKAAB
};
