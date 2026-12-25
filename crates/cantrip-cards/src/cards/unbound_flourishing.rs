use cantrip_api::*;
use cantrip_mechanics::{copy, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast a permanent spell with a mana cost that contains {X}" (CR 107.3, 110.4b, 202.1).
fn permanent_spell_with_x(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::you_cast_a_spell_with_x_in_its_mana_cost(q, me, event)?;
    matches!(*event, Event::SpellCast { spell, .. } if targets::is_permanent_card(&q.chars(spell))).then_some(fired)
}

/// "Double the value of X" of that spell (CR 107.3): the permanent it becomes has that X.
fn double_its_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(spell) = item.subject.object() {
        g.double_x(spell);
    }
    Ok(())
}

/// "Whenever you cast an instant or sorcery spell or activate an ability, if that spell's mana cost or that ability's activation cost
/// contains {X}".
fn instant_sorcery_or_ability_with_x(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::you_cast_or_activate_with_x_in_the_cost(q, me, event)?;
    let counts = match *event {
        Event::SpellCast { spell, .. } => q.chars(spell).is(CardType::Instant) || q.chars(spell).is(CardType::Sorcery),
        _ => true,
    };
    counts.then_some(fired)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::SPELL_CAST, permanent_spell_with_x),
            double_its_x,
            "Whenever you cast a permanent spell with a mana cost that contains {X}, double the value of X.",
        ),
        triggered(
            when_asked(EventMask(EventMask::SPELL_CAST.0 | EventMask::ABILITY_ACTIVATED.0), instant_sorcery_or_ability_with_x),
            copy::copy_that_spell_or_ability,
            "Whenever you cast an instant or sorcery spell or activate an ability, if that spell's mana cost or that ability's activation cost contains {X}, copy that spell or ability. You may choose new targets for the copy.",
        ),
    ],
    ..oracle::UNBOUND_FLOURISHING
};
