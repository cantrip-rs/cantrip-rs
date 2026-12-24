use cantrip_api::*;
use cantrip_mechanics::{targets, triggers::{THIS_ENTERS, if_you_cast_it}};
use cantrip_oracle as oracle;

/// "Target opponent takes an extra turn after this one. Until your next turn, you and planeswalkers you control gain protection from
/// that player" (CR 500.7, 702.16k): the planeswalkers are the ones controlled as this resolves, since the effect gives them an ability
/// (CR 611.2c); the player's own protection is the player's, wherever this creature goes.
fn extra_turn_and_protection_from_them(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let you = item.controller;
    g.add_extra_turns(player, 1);
    g.end_sentence();
    let planeswalkers: Vec<ObjectId> = g.permanents_of(you).into_iter().filter(|&id| g.chars(id).is(CardType::Planeswalker)).collect();
    instruction(g, |g| {
        g.add_player_effect(you, item.object, EffectKind::PlayerProtectionFromPlayer(player), Duration::UntilNextTurnOf(you));
        for id in planeswalkers {
            g.add_effect(item.object, id, EffectKind::ProtectionFromPlayer(player), Duration::UntilNextTurnOf(you));
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        extra_turn_and_protection_from_them,
        "When this creature enters, if you cast it, target opponent takes an extra turn after this one. Until your next turn, you and planeswalkers you control gain protection from that player.",
    )
    .targets(&[targets::OPPONENT])
    .condition(if_you_cast_it)],
    ..oracle::EON_FROLICKER
};
