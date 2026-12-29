use cantrip_api::*;
use cantrip_mechanics::{damage_target, targets};
use cantrip_oracle as oracle;

/// "Nin deals X damage to target creature. That creature's controller draws X cards." (CR 608.2c, 608.2h, 121.1): the
/// controller is read before the damage, then X cards are drawn whatever became of the damage (prevented, or not yet
/// destroying the creature: state-based actions wait, CR 704.3). An illegal target does nothing (CR 608.2b).
fn deal_x_damage_and_its_controller_draws_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let controller = g.controller(creature);
    damage_target(g, item, 0, u32::from(item.x));
    g.end_sentence();
    g.draw(controller, u32::from(item.x));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{X}{U}{R}").and(TAP),
        deal_x_damage_and_its_controller_draws_x,
        "{X}{U}{R}, {T}: Nin deals X damage to target creature. That creature's controller draws X cards.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::NIN_THE_PAIN_ARTIST
};
