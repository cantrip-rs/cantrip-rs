use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_mechanics::triggers::THIS_DIES;
use cantrip_oracle as oracle;

/// "Whenever an opponent casts a spell during your turn" (CR 601.2i, 603.2): a spell cast (CR 707.10: not a copy) by a
/// player other than the ability's controller, while its controller is the active player.
fn opponent_casts_a_spell_during_your_turn(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { player, .. } if *player != me.controller && q.state().turn.active == me.controller => Fired::PLAIN,
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(when_asked(EventMask::SPELL_CAST, opponent_casts_a_spell_during_your_turn), tokens::create_an_elemental_sized_by_creatures_you_control, "Whenever an opponent casts a spell during your turn, create a green and white Elemental creature token with \"This token's power and toughness are each equal to the number of creatures you control.\""),
        triggered(THIS_DIES, tokens::create_an_elemental_sized_by_creatures_you_control, "When this creature dies, create a green and white Elemental creature token with \"This token's power and toughness are each equal to the number of creatures you control.\""),
    ],
    ..oracle::VOICE_OF_RESURGENCE
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELEMENTAL_SIZED_BY_CREATURES_YOU_CONTROL];
