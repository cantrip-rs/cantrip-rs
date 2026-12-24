use cantrip_api::*;
use cantrip_mechanics::statics::{have_haste, other_artifact_creatures_you_control};
use cantrip_mechanics::{damage_target, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "X is the number of tapped artifacts you control" (CR 608.2h): counted as the ability resolves, once, so the damage and the
/// scry use the same number. Attacking artifacts are tapped, and so is any artifact tapped for mana.
fn tapped_artifacts_you_control(g: &dyn Game, player: PlayerId) -> u32 {
    g.permanents_of(player).into_iter().filter(|&id| g.obj(id).tapped && g.chars(id).is(CardType::Artifact)).count() as u32
}

/// "Alibou deals X damage to any target and you scry X": the target was chosen when the trigger went on the stack, even if X is 0
/// (CR 601.2c). The damage is dealt first, then the scry (CR 608.2c). With its only target illegal the ability doesn't resolve, so
/// there is no scry either (CR 608.2b).
fn burn_then_scry(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = tapped_artifacts_you_control(g, item.controller);
    damage_target(g, item, 0, x);
    effects::scry(g, item, x as usize)
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, other_artifact_creatures_you_control, have_haste, "Other artifact creatures you control have haste.")],
    abilities: &[
        triggered(
            when_asked(EventMask::ATTACKS, triggers::you_attack_with_an_artifact_creature),
            burn_then_scry,
            "Whenever one or more artifact creatures you control attack, Alibou deals X damage to any target and you scry X, where X is the number of tapped artifacts you control.",
        )
        .once_per_batch()
        .targets(&[targets::ANY]),
    ],
    ..oracle::ALIBOU_ANCIENT_WITNESS
};
