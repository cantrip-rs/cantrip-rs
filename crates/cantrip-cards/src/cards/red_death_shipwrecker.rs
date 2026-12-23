use cantrip_api::*;
use cantrip_mechanics::{goad, targets};
use cantrip_oracle as oracle;

/// "Goad target creature an opponent controls. That player draws a card. You add {R}." (CR 701.15a, 121.1). The ability targets, so
/// it is not a mana ability (CR 605.1a) and uses the stack. An illegal target does nothing at all, so no mana is added (CR 608.2b).
/// The player who draws is the controller of the goaded creature as the ability resolves.
fn goad_draw_and_add_red(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    goad::goad(g, item, creature);
    let player = g.controller(creature);
    g.draw(player, 1);
    g.add_mana(item.controller, Mana::R, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        goad_draw_and_add_red,
        "Alluring Eyes \u{2014} {T}: Goad target creature an opponent controls. That player draws a card. You add {R}.",
    )
    .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])],
    ..oracle::RED_DEATH_SHIPWRECKER
};
