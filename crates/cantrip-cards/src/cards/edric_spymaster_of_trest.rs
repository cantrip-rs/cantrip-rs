use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

const DRAW: Question = Question::new("Draw", "draw a card?", "", "Draw", "Don't draw");

/// "Its controller may draw a card" (CR 121.3): the controller of the creature that dealt the combat damage (the trigger's
/// subject, "its controller"), as the ability resolves, is asked, and is not offered a draw they can't make
/// (`effects::may_draw`). A player who has left the game is asked nothing (CR 800.4a). The creature may be any creature, its
/// controller any player, opponent of Edric's controller or not.
fn its_controller_may_draw_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    let player = g.controller(creature);
    if g.state().in_game(player) {
        effects::may_draw(g, player, item.object, 1, &DRAW)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, triggers::any_creature_deals_combat_damage_to_an_opponent_of_yours),
        its_controller_may_draw_a_card,
        "Whenever a creature deals combat damage to one of your opponents, its controller may draw a card.",
    )],
    ..oracle::EDRIC_SPYMASTER_OF_TREST
};
