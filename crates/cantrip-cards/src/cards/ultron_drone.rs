use cantrip_api::*;
use cantrip_mechanics::{effects, power_up, tokens};
use cantrip_oracle as oracle;

/// "Put two +1/+1 counters on this creature and create a 2/2 colorless Robot Villain artifact creature token." The
/// token is made even if the creature has left, and only the counters have nothing to go on (CR 609.3).
fn counters_and_robot(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::two_plus_one_counters_on_this(g, item)?;
    tokens::create(g, item.controller, &tokens::ROBOT_VILLAIN, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[power_up::ability(
        cost("{6}"),
        counters_and_robot,
        "Power-up \u{2014} {6}: Put two +1/+1 counters on this creature and create a 2/2 colorless Robot Villain artifact creature token. (Activate each power-up ability only once. Reduce the cost by its mana cost if it entered this turn.)",
    )],
    ..oracle::ULTRON_DRONE
};

pub static EXTRA: &[&CardDef] = &[&tokens::ROBOT_VILLAIN];
