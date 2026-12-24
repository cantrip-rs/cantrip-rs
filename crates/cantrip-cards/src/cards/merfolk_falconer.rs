use cantrip_api::*;
use cantrip_mechanics::{effects, kicker};
use cantrip_oracle as oracle;

/// "Whenever you cast a kicked spell" (CR 702.33d, 603.2): a spell its controller casts that was kicked, as it was cast.
fn you_cast_a_kicked_spell(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } if *player == me.controller && kicker::spell_was_kicked(q, *spell) => Fired::PLAIN,
        _ => None,
    }
}

/// "Whenever you cast a kicked spell, scry 2" (CR 701.22a, 603.2).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, you_cast_a_kicked_spell),
        effects::scry_two,
        "Whenever you cast a kicked spell, scry 2.",
    )],
    ..oracle::MERFOLK_FALCONER
};
