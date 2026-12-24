use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// Whether `player` controls an artifact named `name` (CR 201.2).
fn controls_artifact_named(q: &dyn Query, player: PlayerId, name: &str) -> bool {
    q.permanents_of(player).into_iter().any(|id| q.chars(id).is(CardType::Artifact) && q.chars(id).name == name)
}

/// "Create a 1/1 white Soldier creature token. Create five of those tokens instead if you control artifacts named Crown of Empires
/// and Scepter of Empires." The condition is checked as the ability resolves (CR 608.2) and creates one or five tokens (CR 111.1).
fn create_soldiers(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let both = controls_artifact_named(g, item.controller, "Crown of Empires")
        && controls_artifact_named(g, item.controller, "Scepter of Empires");
    let count = if both { 5 } else { 1 };
    tokens::create(g, item.controller, &tokens::SOLDIER, count)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}, {T}"),
        create_soldiers,
        "{1}, {T}: Create a 1/1 white Soldier creature token. Create five of those tokens instead if you control artifacts named Crown of Empires and Scepter of Empires.",
    )],
    ..oracle::THRONE_OF_EMPIRES
};

pub static EXTRA: &[&CardDef] = &[&tokens::SOLDIER];
