use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, effects, library};
use cantrip_oracle as oracle;

/// "Whenever you cast your first instant, sorcery, or Villain spell each turn" (CR 603.2, 601.2i): the first spell of the turn
/// that is any of the three, one cast before this came to the battlefield included. Villain is read through the words of the
/// card's text (CR 612.2). The spell is the subject.
fn first_instant_sorcery_or_villain(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::SpellCast { spell, player, .. } = event else { return None };
    if *player != me.controller {
        return None;
    }
    let villain = q.words(me.source).subtype(Subtype::Villain);
    let kind = move |chars: &Chars| chars.is(CardType::Instant) || chars.is(CardType::Sorcery) || chars.has_subtype(villain);
    cost_reduction::first_spell_you_cast_this_turn(q, *spell, *player, kind).then_some(Fired { subject: Target::Object(*spell), data: [0, 0] })
}

/// "Exile it, then exile cards from the top of your library until you exile a nonland card. Lady Loki deals damage to each
/// opponent equal to the difference between that spell's mana value and that nonland card's mana value. You may cast that card
/// without paying its mana cost." (CR 406.2, 202.3, 120.3a, 608.2g). The spell's mana value is the one it had, last known if it
/// has left the stack (CR 608.2h). With no nonland card its mana value can't be determined and is 0 in the difference (CR 107.2), and
/// there is no card to cast.
fn exile_it_and_chaos(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(spell) = item.subject else { return Ok(()) };
    let spell_value = g.mana_value(spell);
    if cantrip_api::is_live(g, spell) {
        g.exile(spell);
    }
    g.end_sentence();
    let card = library::exile_until_any_nonland(g, item.controller, None);
    g.end_sentence();
    let difference = spell_value.abs_diff(card.map_or(0, |card| g.mana_value(card)));
    effects::damage_each_opponent(g, item, difference);
    g.end_sentence();
    if let Some(card) = card {
        effects::may_cast_without_paying(g, item.controller, card)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, first_instant_sorcery_or_villain),
        exile_it_and_chaos,
        "Whenever you cast your first instant, sorcery, or Villain spell each turn, exile it, then exile cards from the top of your library until you exile a nonland card. Lady Loki deals damage to each opponent equal to the difference between that spell's mana value and that nonland card's mana value. You may cast that card without paying its mana cost.",
    )],
    ..oracle::LADY_LOKI_AGENT_OF_CHAOS
};
