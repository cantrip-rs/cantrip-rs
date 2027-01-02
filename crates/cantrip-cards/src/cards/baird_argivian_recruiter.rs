use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "If you control a creature with power greater than its base power" (CR 603.4, 208.4): asked as the end step begins and again
/// as the ability resolves.
fn you_control_a_creature_above_its_base_power(q: &dyn Query, asker: &Asker) -> bool {
    q.permanents_of(asker.controller).into_iter().any(|id| {
        let chars = q.chars(id);
        chars.is(CardType::Creature) && chars.power_above_base()
    })
}

/// "Create a 1/1 white Soldier creature token." (CR 111.1, 701.7a)
fn create_a_soldier(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::SOLDIER, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        create_a_soldier,
        "At the beginning of your end step, if you control a creature with power greater than its base power, create a 1/1 white Soldier creature token.",
    )
    .condition(you_control_a_creature_above_its_base_power)],
    ..oracle::BAIRD_ARGIVIAN_RECRUITER
};
