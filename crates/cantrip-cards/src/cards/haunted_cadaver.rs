use cantrip_api::*;
use cantrip_mechanics::{discard_chosen, effects, morph, triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT};
use cantrip_oracle as oracle;

/// Asked about this creature itself, so the question names what would be sacrificed.
static SACRIFICE: Question = Question::new("Sacrifice", "sacrifice it?", "", "Sacrifice it", "Don't sacrifice").no_default();

/// "You may sacrifice it. If you do, that player discards three cards" (CR 118.12, 701.21a): the choice is made as
/// the ability resolves, and is not offered when you can't sacrifice it. The damaged player (the trigger's subject) chooses the
/// three cards (CR 701.9b). Morph {1}{B} (CR 702.37a).
fn sacrifice_it_to_make_that_player_discard_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    let sacrificed = g.can_sacrifice(item.controller, item.object)
        && effects::ask_may(g, item.controller, item.object, Purpose::Ask(&SACRIFICE))?
        && !g.sacrifice(item.controller, &[item.object]).is_empty();
    if sacrificed {
        discard_chosen(g, player, item.object, 3)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{1}{B}")), "Morph {1}{B}")],
    abilities: &[triggered(
        DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        sacrifice_it_to_make_that_player_discard_three,
        "Whenever this creature deals combat damage to a player, you may sacrifice it. If you do, that player discards three cards.",
    )],
    ..oracle::HAUNTED_CADAVER
};
