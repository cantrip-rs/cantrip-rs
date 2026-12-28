use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Target permanent you control gains protection from each of your opponents until end of turn." The opponents are those
/// as the ability resolves (CR 611.2c), one protection from each player (CR 702.16k); the permanent is the target if it is
/// still a legal one, so the sacrificed creature itself fizzles when chosen.
fn protection_from_each_opponent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    instruction(g, |g| {
        for opponent in opponents {
            g.add_effect(item.object, permanent, EffectKind::ProtectionFromPlayer(opponent), Duration::EndOfTurn);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP.and(SACRIFICE_THIS),
        protection_from_each_opponent,
        "{T}, Sacrifice this creature: Target permanent you control gains protection from each of your opponents until end of turn.",
    )
    .targets(&[targets::PERMANENT_YOU_CONTROL])],
    ..oracle::CLIFFSIDE_RESCUER
};
