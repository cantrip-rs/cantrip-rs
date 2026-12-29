use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "It gets +X/+X until end of turn, where X is the number of nonland permanents you control" (CR 608.2h, 611.2a): "you" is the
/// controller of the granted ability, the creature's (CR 109.5), and X is counted once, as the ability resolves.
fn pump_by_nonland_permanents(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = g.permanents_of(item.controller).into_iter().filter(|&id| !g.chars(id).is(CardType::Land)).count() as i32;
    cantrip_mechanics::pump(g, item.object, item.object, x, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    delayed: &[triggered(
        triggers::THIS_ATTACKS_ALONE,
        pump_by_nonland_permanents,
        "Whenever this creature attacks alone, it gets +X/+X until end of turn, where X is the number of nonland permanents you control.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        attached_object,
        statics::grant_delayed_ability,
        "Enchanted creature has \"Whenever this creature attacks alone, it gets +X/+X until end of turn, where X is the number of nonland permanents you control.\"",
    )],
    ..oracle::IDOLIZED
};
