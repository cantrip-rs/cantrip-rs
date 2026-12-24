use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "Whenever you cast a historic spell, draw a card." A cast trigger: it becomes the topmost object on the stack, above the
/// spell (CR 603.3), so it resolves first, and it draws even if that spell is countered.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_historic_spell),
        |g, item| effects::draw(g, item, 1),
        "Whenever you cast a historic spell, draw a card.",
    )],
    ..oracle::JHOIRA_WEATHERLIGHT_CAPTAIN
};
