use cantrip_api::*;
use cantrip_oracle as oracle;

/// "You gain 1 life for each tapped artifact, creature, and land you control" (CR 119.3): the tapped ones counted as the spell
/// resolves, each permanent once however many of those types it is.
fn gain_one_life_for_each_tapped_artifact_creature_and_land_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let tapped = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| g.obj(id).tapped && (g.chars(id).is(CardType::Artifact) || g.chars(id).is(CardType::Creature) || g.chars(id).is(CardType::Land)))
        .count() as i32;
    g.gain_life(item.controller, tapped);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], gain_one_life_for_each_tapped_artifact_creature_and_land_you_control),
    ..oracle::TOIL_TO_RENOWN
};
