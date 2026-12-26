use cantrip_api::*;
use cantrip_mechanics::{chosen_type, effects, morph, pump, trample_until_end_of_turn, triggers};
use cantrip_oracle as oracle;

/// "Creatures of the creature type of your choice get +2/+2 and gain trample until end of turn" (CR 608.2d, 611.2c): the type is chosen as the
/// ability resolves, and the creatures are those of it then, whoever controls them.
fn creatures_of_a_type_get_bigger(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let chosen = chosen_type::creature_type_now(g, item.controller, item.object)?;
    let creatures: Vec<ObjectId> = effects::creatures_on_the_battlefield(g).into_iter().filter(|&id| g.chars(id).has_subtype(chosen)).collect();
    instruction(g, |g| {
        for creature in creatures {
            pump(g, item.object, creature, 2, 2);
            trample_until_end_of_turn(g, item.object, creature);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{1}{G}")), "Morph {1}{G}")],
    abilities: &[triggered(
        triggers::THIS_TURNED_FACE_UP,
        creatures_of_a_type_get_bigger,
        "When this creature is turned face up, creatures of the creature type of your choice get +2/+2 and gain trample until end of turn.",
    )],
    ..oracle::TRIBAL_FORCEMAGE
};
