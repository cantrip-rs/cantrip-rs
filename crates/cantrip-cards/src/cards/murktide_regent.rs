use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

fn instant_or_sorcery(chars: &Chars) -> bool {
    chars.is(CardType::Instant) || chars.is(CardType::Sorcery)
}

/// "This creature enters with a +1/+1 counter on it for each instant and sorcery card exiled with it" (CR 614.1c, 607.2q): the cards its
/// delve exiled that are still in exile.
fn enters_with_a_counter_for_each_spell_card(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    let exiled = g.exiled_with(g.enters_linked(entering));
    entering.counters[CounterKind::PlusOne as usize] += exiled.into_iter().filter(|&card| instant_or_sorcery(&g.chars(card))).count() as i32;
    Ok(())
}

/// "Whenever an instant or sorcery card leaves your graveyard" (CR 603.10a): each card by itself, as it was in the graveyard.
fn instant_or_sorcery_card_leaves_your_graveyard(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::cards_leave_your_graveyard(q, me, event)?;
    instant_or_sorcery(&q.chars(fired.subject.object()?)).then_some(fired)
}

pub static CARD: CardDef = CardDef {
    enters: Some(enters_with_a_counter_for_each_spell_card),
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, instant_or_sorcery_card_leaves_your_graveyard),
        effects::plus_one_counter_on_this,
        "Whenever an instant or sorcery card leaves your graveyard, put a +1/+1 counter on this creature.",
    )],
    ..oracle::MURKTIDE_REGENT
};
