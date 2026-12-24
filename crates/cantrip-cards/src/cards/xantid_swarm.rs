use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, defending player can't cast spells this turn." The defending player is the one this
/// creature attacks (CR 508.5), read as the trigger resolves. "Can't cast spells" is a rule about that player from every
/// zone, until the turn ends (CR 611.2c, 514.2), as Silence and Bilbo's Gambit make it for every opponent.
fn defending_player_cant_cast(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(defending) = g.defending_player(item.object) else { return Ok(()) };
    g.add_player_effect(item.controller, item.object, EffectKind::CantCastSpellsFrom(defending, CastZones::ALL), Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        defending_player_cant_cast,
        "Whenever this creature attacks, defending player can't cast spells this turn.",
    )],
    ..oracle::XANTID_SWARM
};
