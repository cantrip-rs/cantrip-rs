use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Destroy two target nonblack creatures. You lose 5 life." (CR 701.8a, 608.2b, 119.3): the targets still legal are destroyed at
/// once, and the life is lost whatever became of them; with neither legal the spell doesn't resolve and no life is lost.
fn destroy_two_and_lose_five(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.destroy_all(&targets::legal_objects(g, item));
    g.end_sentence();
    g.lose_life(item.controller, 5);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONBLACK_CREATURE.between(2, 2)], destroy_two_and_lose_five),
    ..oracle::RECKLESS_SPITE
};
