use cantrip_api::*;
use cantrip_mechanics::{chosen_type, effects, triggers};
use cantrip_oracle as oracle;

/// "Choose a creature type. Draw a card for each creature you control of that type" (CR 608.2d, 205.3m, 121.1): counted once the type
/// is chosen, Pol Jamaar itself too if it has the type.
fn choose_creature_type_draw_a_card_for_each(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let chosen = chosen_type::creature_type_now(g, you, item.object)?;
    let of_that_type = |id: ObjectId| {
        let chars = g.chars(id);
        chars.is(CardType::Creature) && chars.has_subtype(chosen)
    };
    let count = g.permanents_of(you).into_iter().filter(|&id| of_that_type(id)).count() as u32;
    effects::draw(g, item, count)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        choose_creature_type_draw_a_card_for_each,
        "When Pol Jamaar enters, choose a creature type. Draw a card for each creature you control of that type.",
    )],
    ..oracle::POL_JAMAAR_ILLUSIONIST
};
