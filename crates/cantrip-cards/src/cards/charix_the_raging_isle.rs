use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, permanents_with_subtype_you_control, pump};
use cantrip_oracle as oracle;

/// "{3}: Charix gets +X/-X until end of turn, where X is the number of Islands you control." X is counted once as the ability
/// resolves (CR 608.2h); a land with the Island subtype counts whatever other types or subtypes it has. The word "Island" is read
/// through Charix's own text, so a text-changing effect on Charix changes the subtype counted (CR 612.2).
fn this_gets_plus_x_minus_x_for_the_islands_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let island = g.words(item.object).subtype(Subtype::Island);
    let islands = permanents_with_subtype_you_control(g, item.controller, island) as i32;
    pump(g, item.object, item.object, islands, -islands);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}"),
        this_gets_plus_x_minus_x_for_the_islands_you_control,
        "{3}: Charix gets +X/-X until end of turn, where X is the number of Islands you control.",
    )],
    cost_changes: &[cost_reduction::spells_your_opponents_cast_that_target_this_cost_more::<2>],
    ..oracle::CHARIX_THE_RAGING_ISLE
};
