use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever a player casts a nonblack spell" (CR 105.2, 601.2i, 603.2): any player's spell, this one's controller's included,
/// that is not black as it stands on the stack, "black" read through this card's words (CR 612.2). The trigger is about its
/// caster.
fn a_player_casts_a_nonblack_spell(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match *event {
        Event::SpellCast { spell, player, .. } if !q.chars(spell).colors.has(q.words(me.source).color(Color::Black)) => {
            Fired::about(Target::Player(player))
        }
        _ => None,
    }
}

/// Flying is the core keyword of its JSON.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, a_player_casts_a_nonblack_spell),
        effects::that_player_loses_life::<1>,
        "Whenever a player casts a nonblack spell, that player loses 1 life.",
    )],
    ..oracle::SOOT_IMP
};
