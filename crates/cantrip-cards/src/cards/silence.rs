use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Your opponents can't cast spells this turn." A rule about each player who is an opponent as it resolves (CR 102.3),
/// from every zone, until the turn ends (CR 611.2a). Activated abilities, lands and copies of spells are not casting
/// (CR 101.2, 305.1, 707.10); a spell cast before this resolves stays (it does not touch the stack).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    instruction(g, |g| {
        for opponent in opponents {
            g.add_player_effect(item.controller, item.object, EffectKind::CantCastSpellsFrom(opponent, ZoneKinds::ALL), Duration::EndOfTurn);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::SILENCE };
