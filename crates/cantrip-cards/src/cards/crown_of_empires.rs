use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// Whether `player` controls an artifact named `name` (CR 109.4, 201.2), as it is now.
fn controls_artifact_named(q: &dyn Query, player: PlayerId, name: &str) -> bool {
    q.permanents_of(player).into_iter().any(|id| q.chars(id).is(CardType::Artifact) && q.chars(id).is_named(name))
}

/// "Tap target creature. Gain control of that creature instead if you control artifacts named Scepter of Empires and Throne of
/// Empires." (CR 608.2c, 614.1a): judged as the ability resolves; the creature isn't tapped if you gain control of it (the ruling),
/// and that control has no end (CR 611.2a).
fn tap_or_take(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let you = item.controller;
    if controls_artifact_named(g, you, "Scepter of Empires") && controls_artifact_named(g, you, "Throne of Empires") {
        g.gain_control(item.object, creature, you, Duration::Indefinite);
    } else {
        g.tap(creature);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}, {T}"),
        tap_or_take,
        "{3}, {T}: Tap target creature. Gain control of that creature instead if you control artifacts named Scepter of Empires and Throne of Empires.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::CROWN_OF_EMPIRES
};
