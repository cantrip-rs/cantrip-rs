use cantrip_api::*;
use cantrip_mechanics::{copy, effects, same_name, triggers::you_cast_instant_or_sorcery};
use cantrip_oracle as oracle;

/// "Whenever you cast an instant or sorcery spell that has the same name as a card in your graveyard" (CR 201.2, 601.2i): read as
/// the spell is cast, against the cards in its controller's graveyard then. The spell is on the stack, not in the graveyard, so it
/// never matches itself.
fn instant_or_sorcery_same_name_as_graveyard_card(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = you_cast_instant_or_sorcery(q, me, event)?;
    let spell = fired.subject.object()?;
    q.state().graveyard_cards(me.controller).any(|card| same_name(q, spell, card)).then_some(fired)
}

/// "Whenever you cast an instant or sorcery spell while this enchantment has two or more quest counters on it" (CR 603.2): the
/// counters are part of the trigger event, read as the spell is cast and not again as the ability resolves. It is no intervening
/// "if" (CR 603.4).
fn instant_or_sorcery_while_this_has_two_quest_counters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = you_cast_instant_or_sorcery(q, me, event)?;
    (q.state().obj(me.source).counters(CounterKind::Quest) >= 2).then_some(fired)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::SPELL_CAST, instant_or_sorcery_same_name_as_graveyard_card),
            effects::may_put_a_counter_on_this::<{ CounterKind::Quest as usize }>,
            "Whenever you cast an instant or sorcery spell that has the same name as a card in your graveyard, you may put a quest counter on this enchantment.",
        ),
        triggered(
            when_asked(EventMask::SPELL_CAST, instant_or_sorcery_while_this_has_two_quest_counters),
            copy::may_copy_the_cast_spell,
            "Whenever you cast an instant or sorcery spell while this enchantment has two or more quest counters on it, you may copy that spell. You may choose new targets for the copy.",
        ),
    ],
    ..oracle::PYROMANCER_ASCENSION
};
