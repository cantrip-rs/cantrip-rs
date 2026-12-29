use cantrip_api::*;
use cantrip_mechanics::{damage_each_target, targets};
use cantrip_oracle as oracle;

/// Whether `player` controls an artifact named `name` (CR 109.4, 201.2), as it is now.
fn controls_artifact_named(q: &dyn Query, player: PlayerId, name: &str) -> bool {
    q.permanents_of(player).into_iter().any(|id| q.chars(id).is(CardType::Artifact) && q.chars(id).is_named(name))
}

/// "This artifact deals 1 damage to target player or planeswalker. It deals 3 damage instead if you control artifacts named Crown of
/// Empires and Throne of Empires." (CR 608.2c, 120.3): one amount or the other, judged as the ability resolves (the ruling).
fn deal_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let both = controls_artifact_named(g, item.controller, "Crown of Empires")
        && controls_artifact_named(g, item.controller, "Throne of Empires");
    damage_each_target(g, item, if both { 3 } else { 1 });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        deal_damage,
        "{T}: This artifact deals 1 damage to target player or planeswalker. It deals 3 damage instead if you control artifacts named Crown of Empires and Throne of Empires.",
    )
    .targets(&[targets::PLAYER_OR_PLANESWALKER])],
    ..oracle::SCEPTER_OF_EMPIRES
};
