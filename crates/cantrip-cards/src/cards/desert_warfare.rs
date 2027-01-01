use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, permanents_with_subtype_you_control, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever you sacrifice a Desert and whenever a Desert card is put into your graveyard from your hand or library" (CR 701.21a,
/// 603.10a): a permanent of yours that was a Desert as it was sacrificed, or a Desert card (not a token) moved from your hand or
/// library into your graveyard. The trigger is about the object that moved, whose card "that card" finds (CR 400.7e).
fn desert_sacrificed_or_put_into_your_graveyard(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let desert = q.words(me.source).subtype(Subtype::Desert);
    if let Some(sacrificed) = triggers::sacrificed_by(q, me.controller, event) {
        return if q.chars(sacrificed).has_subtype(desert) { Fired::about(Target::Object(sacrificed)) } else { None };
    }
    match event {
        Event::ZoneChange { old, new, from, to, .. }
            if *to == Zone::graveyard(me.controller)
                && matches!(from.kind(), ZoneKind::Hand | ZoneKind::Library)
                && q.obj(*new).is_card()
                && q.chars(*new).has_subtype(desert) =>
        {
            Fired::about(Target::Object(*old))
        }
        _ => None,
    }
}

/// "Put that card onto the battlefield under your control at the beginning of your next end step" (CR 603.7c): the card, if it is
/// still where it went when the ability resolves; one that leaves that zone before the end step is a new object and stays (the ruling).
fn put_it_back_at_your_next_end_step(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(left) = item.subject.object() else { return Ok(()) };
    let cards = g.found_all_after_move(left);
    if !cards.is_empty() {
        delayed::at_your_next_end_step_about(g, item, 0, &cards);
    }
    Ok(())
}

/// The number of Deserts `player` controls, "Desert" read through the words of `source` (CR 612.2).
fn deserts(q: &dyn Query, source: ObjectId, player: PlayerId) -> usize {
    permanents_with_subtype_you_control(q, player, q.words(source).subtype(Subtype::Desert))
}

/// "If you control five or more Deserts" (CR 603.4): an intervening if, asked as it triggers and again as it resolves.
fn five_or_more_deserts(q: &dyn Query, asker: &Asker) -> bool {
    deserts(q, asker.source, asker.controller) >= 5
}

/// "Create that many 1/1 red, green, and white Sand Warrior creature tokens. They gain haste" (CR 111.1, 608.2h): as many as the
/// Deserts counted as the ability resolves, and they keep haste.
fn create_sand_warriors(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let many = deserts(g, item.object, item.controller) as u32;
    let made = tokens::create(g, item.controller, &tokens::SAND_WARRIOR, many)?;
    g.end_sentence();
    instruction(g, |g| {
        for token in made {
            effects::gain_haste(g, item.object, token);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, desert_sacrificed_or_put_into_your_graveyard),
            put_it_back_at_your_next_end_step,
            "Whenever you sacrifice a Desert and whenever a Desert card is put into your graveyard from your hand or library, put that card onto the battlefield under your control at the beginning of your next end step.",
        ),
        triggered(
            triggers::BEGINNING_OF_YOUR_COMBAT,
            create_sand_warriors,
            "At the beginning of combat on your turn, if you control five or more Deserts, create that many 1/1 red, green, and white Sand Warrior creature tokens. They gain haste.",
        )
        .condition(five_or_more_deserts),
    ],
    delayed: &[delayed_trigger(delayed::return_carried_under_your_control, "Put that card onto the battlefield under your control at the beginning of your next end step.")],
    ..oracle::DESERT_WARFARE
};

pub static EXTRA: &[&CardDef] = &[&tokens::SAND_WARRIOR];
