use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{damage_each_target, targets, unearth};
use cantrip_oracle as oracle;

const FOR_EACH_OPPONENT: TargetSpec = targets::UP_TO_ONE_CREATURE_OF_EACH_OPPONENT.labelled("Creature {player} controls to damage");

/// "For each opponent, Tri-Sentinel deals 3 damage to up to one target creature that player controls" (CR 120.3, 608.2b): each
/// slot still legal is dealt 3 by it, together; a slot whose target has become illegal is left out.
fn three_damage_to_each_chosen_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_each_target(g, item, 3);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            three_damage_to_each_chosen_creature,
            "When Tri-Sentinel enters, for each opponent, Tri-Sentinel deals 3 damage to up to one target creature that player controls.",
        )
        .targets(&[FOR_EACH_OPPONENT]),
        unearth::ability(mana("{7}"), "Unearth {7}"),
    ],
    delayed: &[unearth::EXILE],
    ..oracle::TRI_SENTINEL_ACT_OF_VENGEANCE
};
