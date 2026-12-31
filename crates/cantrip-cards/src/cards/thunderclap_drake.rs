use cantrip_api::*;
use cantrip_mechanics::{commander, copy, cost_reduction, delayed, triggers};
use cantrip_oracle as oracle;

/// "Copy it for each time you've cast your commander from the command zone this game" (CR 603.7b, 707.10, 903.8): the casts are counted
/// as this delayed ability resolves, so one made after the Drake was sacrificed counts too (CR 608.2h).
fn copy_it_for_each_commander_cast(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let times = commander::times_cast_from_the_command_zone(g, item.controller);
    copy::copy_the_cast_spell_times(g, item, times)
}

pub static CARD: CardDef = CardDef {
    cost_changes: &[cost_reduction::instants_and_sorceries_you_cast_cost_less::<1>],
    abilities: &[ability(
        cost("{2}{U}").and(SACRIFICE_THIS),
        delayed::watch_for_the_next::<0>,
        "{2}{U}, Sacrifice this creature: When you next cast an instant or sorcery spell this turn, copy it for each time you've cast your commander from the command zone this game. You may choose new targets for the copies.",
    )],
    delayed: &[triggered(
        triggers::INSTANT_OR_SORCERY_YOU_CAST,
        copy_it_for_each_commander_cast,
        "When you next cast an instant or sorcery spell this turn, copy it for each time you've cast your commander from the command zone this game. You may choose new targets for the copies.",
    )],
    ..oracle::THUNDERCLAP_DRAKE
};
