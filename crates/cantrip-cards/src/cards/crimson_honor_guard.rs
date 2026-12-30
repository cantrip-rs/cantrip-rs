use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::EACH_PLAYERS_END_STEP};
use cantrip_oracle as oracle;

/// "Unless they control a commander" (CR 603.4 read at resolution): the end step's player, whoever controls the commander (CR 903.3d).
/// The player's own permanents, a commander of any owner counting, as `you_control_a_commander` reads them for the controller.
fn deal_four_unless_they_control_a_commander(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(player) = item.subject else { return Ok(()) };
    if g.permanents_of(player).into_iter().any(|id| g.obj(id).commander) {
        return Ok(());
    }
    effects::damage_that_player(g, item, 4)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        EACH_PLAYERS_END_STEP,
        deal_four_unless_they_control_a_commander,
        "At the beginning of each player's end step, this creature deals 4 damage to that player unless they control a commander.",
    )],
    ..oracle::CRIMSON_HONOR_GUARD
};
