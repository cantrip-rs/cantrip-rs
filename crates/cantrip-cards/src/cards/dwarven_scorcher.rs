use cantrip_api::*;
use cantrip_mechanics::{damage_target, effects, targets};
use cantrip_oracle as oracle;

const TAKE_DAMAGE: Question = Question::new(
    "TakeDamage",
    "have Dwarven Scorcher deal 2 damage to you?",
    "Otherwise the creature is dealt 1 damage",
    "Take 2 damage",
    "Let the creature take it",
);

/// "This creature deals 1 damage to target creature unless that creature's controller has this creature deal 2 damage to
/// them." (CR 118.12, 608.2b, 113.7a): the creature's controller chooses as it resolves; if they take it, the creature is
/// dealt nothing. A target that is gone means no choice and no damage. The sacrificed Scorcher deals it as it last existed.
fn damage_unless_controller_takes_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let controller = g.controller(creature);
    if effects::ask_may(g, controller, item.object, Purpose::Ask(&TAKE_DAMAGE))? {
        g.damage(item.object, Target::Player(controller), 2);
    } else {
        damage_target(g, item, 0, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        SACRIFICE_THIS,
        damage_unless_controller_takes_it,
        "Sacrifice this creature: This creature deals 1 damage to target creature unless that creature's controller has this creature deal 2 damage to them.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::DWARVEN_SCORCHER
};
