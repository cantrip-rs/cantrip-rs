use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "Whenever you cast a historic spell" (CR 603.2, 601.2i, 700.6): a spell this permanent's controller casts - from any zone;
/// a copy is not cast (CR 707.10) - that is historic as it is on the stack: legendary, an artifact or a Saga. One cast is one
/// trigger, however many of the three it is (CR 603.2c).
fn you_cast_a_historic_spell(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } if *player == me.controller && triggers::is_historic(q, *spell) => Fired::PLAIN,
        _ => None,
    }
}

/// "Whenever you cast a historic spell, draw a card." A cast trigger: it becomes the topmost object on the stack, above the
/// spell (CR 603.3), so it resolves first, and it draws even if that spell is countered.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, you_cast_a_historic_spell),
        |g, item| effects::draw(g, item, 1),
        "Whenever you cast a historic spell, draw a card.",
    )],
    ..oracle::JHOIRA_WEATHERLIGHT_CAPTAIN
};
