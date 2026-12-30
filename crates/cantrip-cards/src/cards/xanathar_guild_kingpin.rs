use cantrip_api::*;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

/// "That player" is the target and "you" the ability's controller, both fixed as it resolves (CR 611.2a): the effects are about the
/// two players, so they last the turn whatever becomes of Xanathar. The opponent may still play lands and activate abilities; you
/// play the cards by the timing rules and within the land plays of your own.
fn take_over_their_library(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    instruction(g, |g| {
        for kind in [
            EffectKind::CantCastSpellsFrom(player, CastZones::ALL),
            EffectKind::LookAtLibraryTopOf(player),
            EffectKind::PlayFromLibraryTopOf { owner: player, any_color: true },
        ] {
            g.add_player_effect(item.controller, item.object, kind, Duration::EndOfTurn);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        take_over_their_library,
        "At the beginning of your upkeep, choose target opponent. Until end of turn, that player can't cast spells, you may look at the top card of their library any time, you may play the top card of their library, and you may spend mana as though it were mana of any color to cast spells this way.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::XANATHAR_GUILD_KINGPIN
};
