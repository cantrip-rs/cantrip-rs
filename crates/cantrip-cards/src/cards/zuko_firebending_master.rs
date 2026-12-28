use cantrip_api::*;
use cantrip_mechanics::{combat, effects, firebending};
use cantrip_oracle as oracle;

/// "Firebending X, where X is the number of experience counters you have" (CR 702.189a, 122.1): read from the ability's
/// controller as the ability resolves (CR 608.2h), not as it triggers.
fn firebend_experience(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = i64::from(g.state().player(item.controller).experience());
    firebending::add_x(g, item.controller, x);
    Ok(())
}

/// "Whenever you cast a spell during combat" (CR 603.2, 506.1): any spell its controller casts in any step of the combat
/// phase, on anyone's turn.
fn you_cast_a_spell_during_combat(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { player, .. } if *player == me.controller && combat::during_combat(q) => Fired::PLAIN,
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        firebending::trigger_x(firebend_experience, "Firebending X, where X is the number of experience counters you have. (Whenever this creature attacks, add X {R}. This mana lasts until end of combat.)"),
        triggered(
            when_asked(EventMask::SPELL_CAST, you_cast_a_spell_during_combat),
            effects::get_an_experience_counter,
            "Whenever you cast a spell during combat, you get an experience counter.",
        ),
    ],
    ..oracle::ZUKO_FIREBENDING_MASTER
};
