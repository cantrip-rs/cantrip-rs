use cantrip_api::*;
use cantrip_mechanics::{effects, hand, players, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever an opponent sacrifices a nontoken permanent or discards a permanent card" (CR 701.21a, 701.9a, 603.10a): one ability,
/// once for each permanent sacrificed or permanent card discarded, whoever owns it. A permanent card is judged where the discard
/// put it. The subject is the permanent as it was, `data[0]` being 1, or the discarded card, `data[0]` being 0.
fn an_opponent_sacrifices_or_discards(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    if let Some(fired) = triggers::an_opponent_sacrifices_a_nontoken_permanent(q, me, event) {
        return Some(Fired { subject: fired.subject, data: [1, 0] });
    }
    let Event::Discarded { player, .. } = event else { return None };
    if !q.state().opponents(me.controller).any(|o| o == *player) {
        return None;
    }
    match hand::discarded_card(q, event) {
        Some((card, Some(chars))) if targets::is_permanent_card(&chars) => Fired::about(Target::Object(card)),
        _ => None,
    }
}

/// "You may put that card from a graveyard onto the battlefield under your control" (CR 400.7, 110.2a): the card the sacrificed
/// permanent became, or the card discarded, only while it is still in the graveyard it went to (the ruling); one sent elsewhere
/// is not "from a graveyard". Asked as this resolves.
fn put_that_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(subject) = item.subject.object() else { return Ok(()) };
    let found = if item.data[0] == 1 { g.found_all_after_move(subject) } else { vec![subject] };
    let cards: Vec<(ObjectId, PlayerId, bool)> = found
        .into_iter()
        .filter(|&c| g.obj(c).zone.is(ZoneKind::Graveyard) && g.obj(c).became.is_none())
        .map(|c| (c, item.controller, false))
        .collect();
    let Some(&(first, ..)) = cards.first() else { return Ok(()) };
    let entering: Vec<(ObjectId, PlayerId)> = cards.iter().map(|&(card, controller, _)| (card, controller)).collect();
    if effects::ask_may_enter(g, item.controller, first, &entering, Purpose::PutOntoBattlefield)? {
        g.put_all_onto_battlefield_with_counters(&cards, &[])?;
    }
    Ok(())
}

/// Tergrid's Lantern, the modal double-faced card's back face (CR 712.3).
pub static BACK: CardDef = CardDef {
    abilities: &[
        ability(
            TAP,
            players::target_player_loses_life_unless_sacrifices_or_discards::<3>,
            "{T}: Target player loses 3 life unless they sacrifice a nonland permanent of their choice or discard a card.",
        )
        .targets(&[targets::PLAYER]),
        ability(cost("{3}{B}"), effects::untap_self, "{3}{B}: Untap Tergrid's Lantern."),
    ],
    labels: &["Sacrifice a nonland permanent", "Discard a card", "Lose 3 life"],
    ..oracle::TERGRIDS_LANTERN
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask(EventMask::ZONE_CHANGE.0 | EventMask::DISCARDED.0), an_opponent_sacrifices_or_discards),
        put_that_card,
        "Whenever an opponent sacrifices a nontoken permanent or discards a permanent card, you may put that card from a graveyard onto the battlefield under your control.",
    )],
    back: Some(&BACK),
    ..oracle::TERGRID_GOD_OF_FRIGHT
};
