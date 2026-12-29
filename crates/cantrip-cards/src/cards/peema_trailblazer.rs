use cantrip_api::*;
use cantrip_mechanics::{effects, greatest_power, triggers};
use cantrip_oracle as oracle;

/// "You get that many {E}" (CR 107.14, 603.2c): as many energy counters as the damage it dealt in that event.
fn you_get_that_much_energy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.change_energy(item.controller, item.matched_damage_amount() as i32);
    Ok(())
}

/// "Put two +1/+1 counters on this creature. Then draw cards equal to the greatest power among creatures you control." (CR 122.1a,
/// 608.2c, 608.2h): the power is read with the counters on; none is drawn with no creature or none above 0.
fn two_counters_then_draw_for_the_greatest_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::two_plus_one_counters_on_this(g, item)?;
    g.end_sentence();
    let greatest = greatest_power::among_creatures_you_control(&*g, item.controller);
    effects::draw(g, item, greatest.max(0) as u32)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            you_get_that_much_energy,
            "Whenever this creature deals combat damage to a player, you get that many {E} (energy counters).",
        )
        .damage_amount(),
        ability(
            Cost::pay_energy(6),
            two_counters_then_draw_for_the_greatest_power,
            "Exhaust \u{2014} Pay six {E}: Put two +1/+1 counters on this creature. Then draw cards equal to the greatest power among creatures you control. (Activate each exhaust ability only once.)",
        )
        .exhaust(),
    ],
    ..oracle::PEEMA_TRAILBLAZER
};
