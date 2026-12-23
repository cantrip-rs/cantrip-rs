use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "This creature deals 1 damage to each other creature without flying" (CR 120.3): the source is never one of them.
fn deal_one_to_each_other_creature_without_flying(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_creature_where(g, item, 1, |g, id| id != item.object && !g.chars(id).keywords.has(Keyword::Flying));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        deal_one_to_each_other_creature_without_flying,
        "{T}: This creature deals 1 damage to each other creature without flying.",
    )],
    ..oracle::FIRE_ANTS
};
