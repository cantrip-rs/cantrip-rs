use cantrip_api::*;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

/// "That player" is the target and "you" the ability's controller, both fixed as it resolves (CR 611.2c): the effects are about the
/// two players, so they last the turn whatever becomes of Sen Triplets. The opponent may still play lands and take special
/// actions; you play cards of their hand by the timing rules of your own.
fn take_over_their_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let revealed = EffectKind::PlayerPlayRule(AbilityRef::delayed(item.ability.card, 0));
    instruction(g, |g| {
        for kind in [EffectKind::CantCastSpellsFrom(player, CastZones::ALL), EffectKind::PlayerCantActivate(player), revealed] {
            g.add_player_effect(player, item.object, kind, Duration::EndOfTurn);
        }
        g.add_player_effect(item.controller, item.object, EffectKind::PlayFromHandOf(player), Duration::EndOfTurn);
    });
    Ok(())
}

/// The hand of the player the effect is about, who is its "you".
fn their_hand(_: &dyn Query, asker: &Asker, player: PlayerId) -> bool {
    player == asker.controller
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        take_over_their_hand,
        "At the beginning of your upkeep, choose target opponent. This turn, that player can't cast spells or activate abilities and plays with their hand revealed. You may play lands and cast spells from that player's hand this turn.",
    )
    .targets(&[targets::OPPONENT])],
    delayed: &[granted_play_rule(PlayRule::HandRevealed(their_hand), "Plays with their hand revealed.")],
    ..oracle::SEN_TRIPLETS
};
