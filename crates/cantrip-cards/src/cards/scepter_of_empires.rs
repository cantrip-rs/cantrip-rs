use cantrip_api::*;
use cantrip_mechanics::{damage_each_target, players, targets};
use cantrip_oracle as oracle;

/// "This artifact deals 1 damage to target player or planeswalker. It deals 3 damage instead if you control artifacts named Crown of
/// Empires and Throne of Empires." (CR 608.2c, 120.3): one amount or the other, judged as the ability resolves (the ruling).
fn deal_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let both = players::controls_artifact_named(g, item.controller, "Crown of Empires")
        && players::controls_artifact_named(g, item.controller, "Throne of Empires");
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
