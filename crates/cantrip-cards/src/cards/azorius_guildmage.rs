use cantrip_api::*;
use cantrip_mechanics::{counter_target_ability, effects, targets};
use cantrip_oracle as oracle;

/// "{2}{W}: Tap target creature." (CR 602.2, 701.26a): the tap of a creature chosen as the ability is put on the stack.
/// "{2}{U}: Counter target activated ability. (Mana abilities can't be targeted.)" (CR 701.6a, 605.3b): see `counter_it`.
fn counter_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    counter_target_ability(g, item, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{2}{W}"), effects::tap_targets, "{2}{W}: Tap target creature.").targets(&[targets::CREATURE]),
        ability(cost("{2}{U}"), counter_it, "{2}{U}: Counter target activated ability. (Mana abilities can't be targeted.)")
            .targets(&[target(targets::activated_ability_filter)]),
    ],
    ..oracle::AZORIUS_GUILDMAGE
};
