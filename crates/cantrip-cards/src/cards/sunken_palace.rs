use cantrip_api::*;
use cantrip_mechanics::{copy, mana, triggers};
use cantrip_oracle as oracle;

/// "When you spend this mana to cast a spell or activate an ability" (CR 603.7a, 106.3): the ability rides the mana
/// (`Adds::when_spent`), about the spell or the ability on the stack, a permanent spell too. A mana ability is not on the stack to be
/// copied (CR 605.3b).
fn spent_on_a_spell_or_ability(q: &dyn Query, _: &Asker, event: &Event) -> Option<Fired> {
    match *event {
        Event::SpellCast { spell, .. } => Fired::about(Target::Object(spell)),
        _ => Fired::about(triggers::activated_ability_on_stack(q, event)?),
    }
}

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[
        mana_ability(TAP, add(Mana::U), "{T}: Add {U}."),
        mana_ability(
            cost("{1}{U}, {T}").and(exile_from_graveyard(7)),
            add(Mana::U).when_spent(0),
            "{1}{U}, {T}, Exile seven cards from your graveyard: Add {U}. When you spend this mana to cast a spell or activate an ability, copy that spell or ability. You may choose new targets for the copy. (Mana abilities can't be copied.)",
        ),
    ],
    delayed: &[triggered(
        when_asked(EventMask(EventMask::SPELL_CAST.0 | EventMask::ABILITY_ACTIVATED.0), spent_on_a_spell_or_ability),
        copy::copy_that_spell_or_ability,
        "When you spend this mana to cast a spell or activate an ability, copy that spell or ability. You may choose new targets for the copy.",
    )],
    ..oracle::SUNKEN_PALACE
};
