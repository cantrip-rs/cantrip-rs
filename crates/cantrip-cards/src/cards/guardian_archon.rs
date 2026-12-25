use cantrip_api::*;
use cantrip_mechanics::{choose, targets};
use cantrip_oracle as oracle;

/// "You and target permanent you control each gain protection from the chosen player until end of turn" (CR 702.16k, 611.2c): the
/// player revealed as the cost was paid, whatever has become of this creature since (CR 608.2h). Its one target illegal, the
/// ability doesn't resolve and you gain nothing either (CR 608.2b).
fn you_and_target_gain_protection(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (Some(permanent), Some(chosen)) = (targets::object(g, item, 0), item.revealed_player()) else { return Ok(()) };
    instruction(g, |g| {
        g.add_player_effect(item.controller, item.object, EffectKind::PlayerProtectionFromPlayer(chosen), Duration::EndOfTurn);
        g.add_effect(item.object, permanent, EffectKind::ProtectionFromPlayer(chosen), Duration::EndOfTurn);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(choose::secretly_choose_an_opponent),
    abilities: &[ability(
        REVEAL_SECRET_PLAYER,
        you_and_target_gain_protection,
        "Reveal the player you chose: You and target permanent you control each gain protection from the chosen player until end of turn. Activate only once.",
    )
    .targets(&[targets::PERMANENT_YOU_CONTROL])
    .once()],
    ..oracle::GUARDIAN_ARCHON
};
