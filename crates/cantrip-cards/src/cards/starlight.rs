use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "You gain 3 life for each black creature target opponent controls" (CR 119.3, 608.2b, 608.2c): the creatures the chosen opponent
/// controls that are black, counted as the spell resolves, the colour read through this card's text (CR 612.2). A black permanent
/// that is not a creature is not counted.
fn gain_3_life_for_each_black_creature_target_opponent_controls(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let black = g.words(item.object).color(Color::Black);
    let creatures = g
        .permanents_of(opponent)
        .into_iter()
        .filter(|&id| g.chars(id).is(CardType::Creature) && g.chars(id).colors.has(black))
        .count() as i32;
    effects::gain_life(g, item, 3 * creatures)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::OPPONENT], gain_3_life_for_each_black_creature_target_opponent_controls),
    ..oracle::STARLIGHT
};
