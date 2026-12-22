use cantrip_api::*;
use cantrip_mechanics::replacements::BUYBACK;
use cantrip_mechanics::{choose, targets};
use cantrip_oracle as oracle;

/// "Target permanent or suspended card" (CR 115.1): a suspended card is one in exile that has suspend and a time counter on
/// it (CR 702.62b), whoever owns it.
fn permanent_or_suspended_card(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::permanent(q, id) || {
        let card = q.obj(id);
        card.zone.is(ZoneKind::Exile)
            && card.became.is_none()
            && card.counters(CounterKind::Time) > 0
            && q.chars(id).has(Keyword::Suspend)
    })
}

/// "Choose a counter on target permanent or suspended card. Remove that counter from that permanent or card or put another of
/// those counters on it." (CR 122.1, 608.2d): the spell's controller chooses the kind of counter and then which to do, both as
/// the spell resolves. A target with no counters has none to choose, so nothing happens.
fn remove_it_or_put_another(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(object) = targets::object(g, item, 0) else { return Ok(()) };
    let Some(kind) = g.choose_counter_kind(item.controller, item.object, object)? else { return Ok(()) };
    let card = g.card_id(&CARD);
    if choose::one_of(g, item.controller, item.object, vec![Label::Card(card, 0), Label::Card(card, 1)])? == 0 {
        g.remove_counters(object, kind, 1);
    } else {
        g.add_counters(object, kind, 1);
    }
    Ok(())
}

/// "Buyback {3} (You may pay an additional {3} as you cast this spell. If you do, put this card into your hand as it
/// resolves.)" (CR 702.27a): the buyback cost is paid, so BUYBACK sends the card to its owner's hand instead of the graveyard.
pub static CARD: CardDef = CardDef {
    spell: spell(&[target(permanent_or_suspended_card)], remove_it_or_put_another),
    labels: &["Remove that counter", "Put another of those counters on it"],
    kicker: kicker(mana("{3}")),
    replacements: &[BUYBACK],
    ..oracle::CLOCKSPINNING
};
