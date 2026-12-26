use cantrip_api::*;
use cantrip_mechanics::{damage_target, targets, tokens};
use cantrip_oracle as oracle;

/// "Choose target creature, then roll a d20. 1—9 | This artifact deals 5 damage to that creature. 10—20 | This artifact deals 5 damage to
/// that creature. Create a Treasure token" (CR 706.3): the creature is a target, so with it illegal nothing is rolled (CR 608.2b).
fn roll_for_spiked_pit_trap(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    match g.roll_die(item.controller, 20).result {
        1..=9 => {
            damage_target(g, item, 0, 5);
            Ok(())
        }
        10..=20 => {
            damage_target(g, item, 0, 5);
            tokens::create_a_treasure(g, item)
        }
        _ => Ok(()),
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{5}").and(TAP).and(SACRIFICE_THIS),
        roll_for_spiked_pit_trap,
        "{5}, {T}, Sacrifice this artifact: Choose target creature, then roll a d20. 1\u{2014}9 | This artifact deals 5 damage to that creature. 10\u{2014}20 | This artifact deals 5 damage to that creature. Create a Treasure token.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::SPIKED_PIT_TRAP
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
