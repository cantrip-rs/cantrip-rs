use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Draw a card for each tapped creature target opponent controls." (CR 121.2, 608.2h): the controller draws one card for each
/// creature the target opponent controls that is tapped as this resolves. A target that is no longer legal is not dealt with
/// and nothing is drawn (CR 608.2b).
fn draw_for_each_tapped_creature_of_target_opponent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let tapped = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| g.controller(id) == opponent && g.obj(id).tapped && g.chars(id).is(CardType::Creature))
        .count() as u32;
    effects::draw(g, item, tapped)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::OPPONENT], draw_for_each_tapped_creature_of_target_opponent),
    ..oracle::BORROWING_100_000_ARROWS
};
