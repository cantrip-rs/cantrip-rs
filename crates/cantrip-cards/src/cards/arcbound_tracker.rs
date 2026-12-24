use cantrip_api::*;
use cantrip_mechanics::{effects, modular};
use cantrip_oracle as oracle;

/// "Whenever you cast a spell other than your first spell each turn" (CR 601.2i, 603.2): the second or a later spell its
/// controller casts in a turn, anyone's turn (`Event::SpellCast::nth`, counted from the turn's start, so the spells cast before
/// Arcbound Tracker arrived count, itself included).
fn you_cast_a_spell_other_than_your_first_each_turn(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { nth: 2.., player, .. } if *player == me.controller => Fired::PLAIN,
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    enters: Some(modular::enters::<2>),
    abilities: &[
        modular::TRIGGER,
        triggered(
            when_asked(EventMask::SPELL_CAST, you_cast_a_spell_other_than_your_first_each_turn),
            effects::plus_one_counter_on_this,
            "Whenever you cast a spell other than your first spell each turn, put a +1/+1 counter on this creature.",
        ),
    ],
    ..oracle::ARCBOUND_TRACKER
};
