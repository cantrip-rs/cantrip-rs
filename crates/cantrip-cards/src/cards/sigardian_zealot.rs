use cantrip_api::*;
use cantrip_mechanics::{choose, effects, pump, select, targets, triggers::BEGINNING_OF_YOUR_COMBAT};
use cantrip_oracle as oracle;

/// "At the beginning of combat on your turn, choose any number of creatures with different powers. Each of them gets +X/+X and gains
/// vigilance until end of turn, where X is this creature's power" (CR 608.2h): the choice is made as the ability resolves, among all
/// creatures, whoever controls them. X is this creature's power then, or its last known power once it has left the battlefield; a
/// negative X counts as 0 (CR 107.1b).
fn pump_chosen_by_this_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let eligible = effects::creatures_on_the_battlefield(g);
    let rule = select::Selection::new(select::ANY_NUMBER).with(select::DIFFERENT_POWERS);
    let chosen = choose::select(g, item.controller, item.object, Purpose::Choose, eligible, rule)?;
    let x = targets::power_or_last_known(g, item.object).max(0);
    instruction(g, |g| {
        for creature in chosen {
            pump(g, item.object, creature, x, x);
            effects::gain_until_end_of_turn(g, item.object, creature, Keyword::Vigilance);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        BEGINNING_OF_YOUR_COMBAT,
        pump_chosen_by_this_power,
        "At the beginning of combat on your turn, choose any number of creatures with different powers. Each of them gets +X/+X and gains vigilance until end of turn, where X is this creature's power.",
    )],
    ..oracle::SIGARDIAN_ZEALOT
};
