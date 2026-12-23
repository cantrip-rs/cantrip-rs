use cantrip_api::*;
use cantrip_mechanics::{artifacts_you_control, pump, targets};
use cantrip_oracle as oracle;

/// "{3}{G}, {T}: Target creature gets +X/+X until end of turn, where X is the number of artifacts your opponents control." X counts
/// each opponent's artifacts as this resolves (CR 608.2h); in a two-player game the opponent is the other player (CR 102.2). With the target
/// illegal nothing happens (CR 608.2b).
fn target_creature_gets_plus_x_x_for_opponents_artifacts(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    let mut x = 0;
    for opponent in opponents {
        x += artifacts_you_control(g, opponent) as i32;
    }
    pump(g, item.object, creature, x, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}{G}").and(TAP),
        target_creature_gets_plus_x_x_for_opponents_artifacts,
        "{3}{G}, {T}: Target creature gets +X/+X until end of turn, where X is the number of artifacts your opponents control.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::VIRIDIAN_LOREBEARERS
};
