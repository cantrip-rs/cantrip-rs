use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers, werewolves};
use cantrip_oracle as oracle;

const DESTROY: Question = Question::new(
    "DestroyArtifact",
    "destroy the targeted artifact?",
    "If it is put into a graveyard this way, this creature deals 3 damage to its controller",
    "Destroy it",
    "Don't destroy",
);

/// "You may destroy target artifact. If that artifact is put into a graveyard this way, this creature deals 3 damage to that
/// artifact's controller." The "may" is asked as the ability resolves, the target chosen before (CR 603.3d, 608.2d). One that is
/// indestructible, regenerates or goes to another zone instead deals no damage; the controller is the one it had as it left the
/// battlefield (CR 608.2h), and a token was put into a graveyard too (CR 111.7).
fn may_destroy_then_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(artifact) = targets::object(g, item, 0) else { return Ok(()) };
    if !effects::ask_may(g, item.controller, item.object, Purpose::Ask(&DESTROY))? {
        return Ok(());
    }
    let destroyed = g.destroy_all(&[artifact]);
    if !effects::put_into_a_graveyard(g, &destroyed).is_empty() {
        g.damage(item.object, Target::Player(g.controller(artifact)), 3);
    }
    Ok(())
}

pub static BACK: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_TRANSFORMS,
            may_destroy_then_damage,
            "Whenever this creature transforms into Werewolf Ransacker, you may destroy target artifact. If that artifact is put into a graveyard this way, this creature deals 3 damage to that artifact's controller.",
        )
        .targets(&[targets::ARTIFACT]),
        werewolves::TRANSFORM_AFTER_TWO_SPELLS,
    ],
    ..oracle::WEREWOLF_RANSACKER
};

pub static CARD: CardDef = CardDef {
    abilities: &[werewolves::TRANSFORM_AFTER_NO_SPELLS],
    back: Some(&BACK),
    ..oracle::AFFLICTED_DESERTER
};
