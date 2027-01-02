use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Whenever a player casts an artifact spell" (CR 601.2i, 603.2): any player's spell, the ability's controller's own included,
/// as long as it is an artifact spell. The caster is the trigger's subject (CR 603.2).
fn a_player_casts_an_artifact_spell(q: &dyn Query, _me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } if q.chars(*spell).is(CardType::Artifact) => Fired::about(Target::Player(*player)),
        _ => None,
    }
}

/// "That player gains control of this creature" (CR 611.2a): the player who cast the spell, whatever has become of it.
fn that_player_gains_control_of_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = item.subject.player() {
        g.gain_control(item.object, item.object, player, Duration::Indefinite);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, a_player_casts_an_artifact_spell),
        that_player_gains_control_of_this,
        "Whenever a player casts an artifact spell, that player gains control of this creature. (This effect lasts indefinitely.)",
    )],
    ..oracle::DROOLING_OGRE
};
