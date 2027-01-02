use cantrip_api::*;
use cantrip_mechanics::{effects, lands, permanents_with_subtype_you_control, targets, triggers};
use cantrip_oracle as oracle;

const DESTROY: Question = Question::new(
    "DestroyArtifact",
    "destroy the targeted artifact?",
    "If it is put into a graveyard this way, this creature deals damage to its controller equal to the number of Allies you control",
    "Destroy it",
    "Don't destroy",
);

/// "You may destroy target artifact. If that artifact is put into a graveyard this way, this creature deals damage to that
/// artifact's controller equal to the number of Allies you control." (CR 608.2d, 608.2h) The controller is the one the artifact
/// had as it last was on the battlefield; the Allies are counted as the damage is dealt, the word read through this
/// creature's text (CR 612.2). One that stays, or goes somewhere else, deals none (the 2013-07-01 ruling).
fn may_destroy_then_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(artifact) = targets::object(g, item, 0) else { return Ok(()) };
    if !effects::ask_may(g, item.controller, item.object, Purpose::Ask(&DESTROY))? {
        return Ok(());
    }
    let destroyed = g.destroy_all(&[artifact]);
    if !effects::put_into_a_graveyard(g, &destroyed).is_empty() {
        g.end_sentence();
        let ally = g.words(item.object).subtype(Subtype::Ally);
        let allies = permanents_with_subtype_you_control(g, item.controller, ally) as u32;
        g.damage(item.object, Target::Player(g.controller(artifact)), allies);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_of_subtype_you_control_enters::<{ lands::sub(Subtype::Ally) }>),
        may_destroy_then_damage,
        "Whenever this creature or another Ally you control enters, you may destroy target artifact. If that artifact is put into a graveyard this way, this creature deals damage to that artifact's controller equal to the number of Allies you control.",
    )
    .targets(&[targets::ARTIFACT])],
    ..oracle::TUKTUK_SCRAPPER
};
