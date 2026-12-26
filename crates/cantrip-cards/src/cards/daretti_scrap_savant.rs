use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, sacrifice_chosen, targets, tokens};
use cantrip_oracle as oracle;

fn is_artifact(c: &Chars) -> bool {
    c.is(CardType::Artifact)
}

/// -2: "Sacrifice an artifact. If you do, return target artifact card from your graveyard to the battlefield." The
/// artifact is chosen as the ability resolves (CR 701.21a); the return happens only if one was sacrificed
/// (CR 608.2c), and only to a target still legal (CR 608.2b).
fn minus_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    // "If you do" (CR 608.2c): nothing returns when no artifact was sacrificed - none controlled, or none that can be.
    if sacrifice_chosen(g, you, item.object, 1, is_artifact)?.is_empty() {
        return Ok(());
    }
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    g.put_onto_battlefield(card, you, false)?;
    Ok(())
}

fn make_emblem(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_emblem(g, item.controller, &EMBLEM);
    Ok(())
}

// --- The emblem ---------------------------------------------------------------------------------------------------

/// "Whenever an artifact is put into your graveyard from the battlefield": your graveyard is the card owner's, and it
/// was an artifact as it last was on the battlefield (CR 603.10a). The trigger is about that artifact, whose card in the
/// graveyard "that card" finds (CR 400.7e).
fn artifact_to_your_graveyard(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, from, to, .. }
            if from.is(ZoneKind::Battlefield) && *to == Zone::graveyard(q.controller(source)) && q.chars(*old).is(CardType::Artifact) =>
        {
            Fired::about(Target::Object(*old))
        }
        _ => None,
    }
}

/// Set up "at the beginning of the next end step, return that card to the battlefield" (CR 603.7), about the card in
/// the graveyard, every card of a merged artifact (CR 731.3c). Created even when the card has already left the graveyard (CR
/// 603.7c).
fn schedule_return(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = item.subject.object().map(|artifact| g.found_all_after_move(artifact)).unwrap_or_default();
    delayed::at_next_end_step_about(g, item, 0, &cards);
    Ok(())
}

pub static EMBLEM: CardDef = CardDef {
    name: "Daretti, Scrap Savant emblem",
    has_cost: false,
    abilities: &[triggered(when(EventMask::ZONE_CHANGE, artifact_to_your_graveyard), schedule_return, "Whenever an artifact is put into your graveyard from the battlefield, return that card to the battlefield at the beginning of the next end step.")],
    delayed: &[delayed_trigger(delayed::return_subject_to_battlefield, "Return that card to the battlefield.")],
    text: "Whenever an artifact is put into your graveyard from the battlefield, return that card to the battlefield at the beginning of the next end step.",
    ..CardDef::BLANK
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(2), effects::discard_up_to_then_draw_that_many::<2>, "+2: Discard up to two cards, then draw that many cards."),
        ability(loyalty(-2), minus_two, "\u{2212}2: Sacrifice an artifact. If you do, return target artifact card from your graveyard to the battlefield.")
            .targets(&[targets::ARTIFACT_CARD_IN_YOUR_GRAVEYARD]),
        ability(loyalty(-10), make_emblem, "\u{2212}10: You get an emblem with \"Whenever an artifact is put into your graveyard from the battlefield, return that card to the battlefield at the beginning of the next end step.\""),
    ],
    ..oracle::DARETTI_SCRAP_SAVANT
};

pub static EXTRA: &[&CardDef] = &[&EMBLEM];
