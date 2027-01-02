use cantrip_api::*;
use cantrip_mechanics::{sacrifice_one_of, triggers::THIS_ATTACKS_OR_BLOCKS};
use cantrip_oracle as oracle;

/// "Sacrifice another creature or land" (CR 701.21a): its controller chooses one creature or land they control other than this
/// creature, or takes the only one there is. With none, nothing happens (the ruling).
fn sacrifice_another_creature_or_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let eligible: Vec<ObjectId> = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| id != item.object && (g.chars(id).is(CardType::Creature) || g.chars(id).is(CardType::Land)))
        .collect();
    sacrifice_one_of(g, item.controller, item.object, 1, eligible).map(drop)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS_OR_BLOCKS,
        sacrifice_another_creature_or_land,
        "Whenever this creature attacks or blocks, sacrifice another creature or land.",
    )],
    ..oracle::MORKRUT_NECROPOD
};
