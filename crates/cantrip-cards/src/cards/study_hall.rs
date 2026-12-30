use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "When you spend this mana to cast your commander" (CR 106.6, 603.7, 903.3): the spell it was spent on is a commander its
/// controller owns, from whichever zone it was cast. The spell is the subject, so its casts are counted.
fn spent_on_your_commander(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, .. } if q.state().obj(*spell).commander_id.is_some() && q.state().obj(*spell).owner == me.controller => {
            Fired::about(Target::Object(*spell))
        }
        _ => None,
    }
}

/// "Scry X, where X is the number of times it's been cast from the command zone this game" (CR 701.22, 903.8): that commander's casts,
/// the one this mana paid for among them, and no other commander's.
fn scry_for_each_cast(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(identity) = item.subject.object().and_then(|spell| g.obj(spell).commander_id) else { return Ok(()) };
    let casts = g.history().commander_casts_from_command_zone(g.state(), identity);
    effects::scry(g, item, casts as usize)
}

const WHEN_SPENT: &str = "When you spend this mana to cast your commander, scry X, where X is the number of times it's been cast from the command zone this game.";

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        mana_ability(
            cost("{1}, {T}"),
            add_any_color(1).when_spent(0),
            "{1}, {T}: Add one mana of any color. When you spend this mana to cast your commander, scry X, where X is the number of times it's been cast from the command zone this game.",
        ),
    ],
    delayed: &[triggered(when_asked(EventMask::SPELL_CAST, spent_on_your_commander), scry_for_each_cast, WHEN_SPENT)],
    ..oracle::STUDY_HALL
};
