use cantrip_api::*;
use cantrip_mechanics::effects::ask_may;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "ExileForColfenorsUrn",
    "exile the creature card with Colfenor's Urn?",
    "It returns to the battlefield if the Urn is sacrificed with three or more cards exiled with it",
    "Exile it",
    "Don't",
);

/// "Whenever a creature with toughness 4 or greater is put into your graveyard from the battlefield" (CR 603.10a, 404.1): a
/// creature as it last was on the battlefield, so its toughness then, a token too, going to the graveyard of the Urn's
/// controller, who is its owner.
fn a_tough_creature_into_your_graveyard(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let creature = triggers::dying_into_your_graveyard(q, me, event, |q, id| {
        let chars = q.chars(id);
        chars.is(CardType::Creature) && chars.toughness.is_some_and(|toughness| toughness >= 4)
    })?;
    Fired::about(Target::Object(creature))
}

/// "You may exile it" (CR 608.2d): only the card it became, while it is still there (CR 400.7); a token has none (the
/// ruling). The card is exiled with this Urn (CR 607.2a).
fn may_exile_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = item.subject.object() else { return Ok(()) };
    let cards = g.found_all_after_move(creature);
    if cards.is_empty() || !ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        return Ok(());
    }
    g.exile_with(&cards, g.linked(item), false);
    Ok(())
}

/// "If three or more cards have been exiled with this artifact" (CR 603.4): every card exiled with this Urn over the game,
/// one that has left exile since included (the ruling), and none of another Urn's, or of this card before it last entered
/// (CR 400.7, 607.2a).
fn three_cards_have_been_exiled_with_it(q: &dyn Query, asker: &Asker) -> bool {
    let by = q.linked_to(asker);
    q.history()
        .all()
        .iter()
        .filter(|record| {
            matches!(record.event, Event::ZoneChange { new, to, .. }
                if to.is(ZoneKind::Exile) && q.obj(new).exiled.is_some_and(|link| link.is_by_in(q.state(), by)))
        })
        .count()
        >= 3
}

/// "Sacrifice it. If you do, return those cards to the battlefield under their owner's control" (CR 118.12, 607.2a): an Urn
/// that can't be sacrificed (gone, or another player's) returns nothing (the ruling); those cards still in exile return
/// together.
fn sacrifice_it_and_return_them(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let by = g.linked(item);
    if g.sacrifice(item.controller, &[item.object]).is_empty() {
        return Ok(());
    }
    g.end_sentence();
    let cards: Vec<(ObjectId, PlayerId)> = g.exiled_with(by).into_iter().map(|card| (card, g.obj(card).owner)).collect();
    g.put_all_onto_battlefield(&cards)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, a_tough_creature_into_your_graveyard),
            may_exile_it,
            "Whenever a creature with toughness 4 or greater is put into your graveyard from the battlefield, you may exile it.",
        ),
        triggered(
            triggers::EACH_END_STEP,
            sacrifice_it_and_return_them,
            "At the beginning of the end step, if three or more cards have been exiled with this artifact, sacrifice it. If you do, return those cards to the battlefield under their owner's control.",
        )
        .condition(three_cards_have_been_exiled_with_it),
    ],
    ..oracle::COLFENORS_URN
};
