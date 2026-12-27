use cantrip_api::*;
use cantrip_mechanics::targets::filters;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// "Draw a card, then create a Food token" (CR 121.1, 111.10b): the draw first, then the Food.
fn draw_then_create_a_food(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 1)?;
    tokens::create_a_food_token(g, item)
}

pub static EXTRA: &[&CardDef] = &[&tokens::FOOD];

/// "{1}, {T}, Sacrifice another creature" as the cost (CR 118.3): the creature sacrificed is another one, not this Patrol.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}, {T}").and(Cost::sacrifice(1, filters::another_creature)),
        draw_then_create_a_food,
        "{1}, {T}, Sacrifice another creature: Draw a card, then create a Food token. (It's an artifact with \"{2}, {T}, Sacrifice this token: You gain 3 life.\")",
    )],
    ..oracle::CIRITH_UNGOL_PATROL
};
