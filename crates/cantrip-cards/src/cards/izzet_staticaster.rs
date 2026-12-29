use cantrip_api::*;
use cantrip_mechanics::{same_name, targets};
use cantrip_oracle as oracle;

/// "This creature deals 1 damage to target creature and each other creature with the same name as that creature." (CR 201.2a,
/// 120.3): the target, nameless or not, and every other creature with its name, all dealt at once.
fn ping_the_namesakes(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(target) = targets::object(g, item, 0) else { return Ok(()) };
    let damage: Vec<(ObjectId, Target, u32)> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| id == target || g.chars(id).is(CardType::Creature) && same_name(g, target, id))
        .map(|id| (item.object, Target::Object(id), 1))
        .collect();
    g.damage_together(&damage);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        ping_the_namesakes,
        "{T}: This creature deals 1 damage to target creature and each other creature with the same name as that creature.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::IZZET_STATICASTER
};
