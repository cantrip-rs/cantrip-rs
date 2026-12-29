use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "When Ori enters, destroy all artifacts and enchantments your opponents control. You gain 1 life for each permanent
/// destroyed this way." (CR 701.8a, 119.3): the artifacts and enchantments of every opponent, destroyed together, and one
/// life for each that really left the battlefield. Ob Nixilis, the Ascended prints the same destroy-and-gain step over
/// creatures.
fn destroy_opposing_artifacts_and_enchantments(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let opponents: Vec<PlayerId> = g.state().opponents(you).collect();
    let doomed: Vec<ObjectId> = opponents
        .iter()
        .flat_map(|&player| g.permanents_of(player))
        .filter(|&id| g.chars(id).is(CardType::Artifact) || g.chars(id).is(CardType::Enchantment))
        .collect();
    effects::destroy_all_and_gain_life_for_each_destroyed(g, you, &doomed, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        destroy_opposing_artifacts_and_enchantments,
        "When Ori enters, destroy all artifacts and enchantments your opponents control. You gain 1 life for each permanent destroyed this way.",
    )],
    ..oracle::ORI_PLATE_STACKER
};
