use cantrip_api::*;
use cantrip_mechanics::{chosen_type, effects, pump};
use cantrip_oracle as oracle;

/// "Choose a creature type. Creatures you control of the chosen type get +1/+0 and gain indestructible until end of turn" (CR 608.2d,
/// 205.3m, 702.12b): the creatures that have the type as the spell resolves, both for the turn whatever they become later (CR 611.2c).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let chosen = chosen_type::creature_type_now(g, you, item.object)?;
    let creatures: Vec<ObjectId> = g
        .permanents_of(you)
        .into_iter()
        .filter(|&id| {
            let chars = g.chars(id);
            chars.is(CardType::Creature) && chars.has_subtype(chosen)
        })
        .collect();
    instruction(g, |g| {
        for creature in creatures {
            pump(g, item.object, creature, 1, 0);
            effects::gain_indestructible_until_end_of_turn(g, item.object, creature);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::AND_THEY_SHALL_KNOW_NO_FEAR };
