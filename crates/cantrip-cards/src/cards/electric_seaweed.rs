use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "This creature deals 1 damage to each non-Wall creature" (CR 120.3, 603.7e): the source is this creature, as it last existed if it has
/// left (CR 608.2h); the word Wall is read through its text (CR 612.2).
fn deal_1_to_each_non_wall(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let wall = g.words(item.object).subtype(Subtype::Wall);
    effects::damage_each_creature_not_of_subtype(g, item, wall, 1);
    Ok(())
}

/// "Until end of turn, whenever another creature dies" (CR 603.7a): made as the enters ability resolves, it watches the rest of the turn
/// whether or not this creature is still on the battlefield.
fn watch_deaths_until_end_of_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    delayed::this_turn(g, item, item.object);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            watch_deaths_until_end_of_turn,
            "When this creature enters, until end of turn, whenever another creature dies, this creature deals 1 damage to each non-Wall creature.",
        ),
        ability(TAP, effects::damage_first_target::<1>, "{T}: This creature deals 1 damage to any target.").targets(&[targets::ANY]),
    ],
    delayed: &[triggered(
        triggers::ANOTHER_CREATURE_DIES,
        deal_1_to_each_non_wall,
        "Whenever another creature dies, this creature deals 1 damage to each non-Wall creature.",
    )],
    ..oracle::ELECTRIC_SEAWEED
};
