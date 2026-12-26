use cantrip_api::*;
use cantrip_mechanics::{attractions, choose, copy, library, targets, triggers};
use cantrip_oracle as oracle;

fn instant_or_sorcery_card_in_your_graveyard_with_mana_value_x(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard(q, asker, t, &[CardType::Instant, CardType::Sorcery])
        && matches!(t, Target::Object(id) if targets::mana_value_is_x(q, id))
}

/// "Exile target instant or sorcery card with mana value X from your graveyard and choose an Attraction you control that doesn't
/// have a midway counter on it. Put a midway counter on it. For as long as that Attraction is on the battlefield, whenever you
/// visit it, copy the exiled card. You may cast the copy without paying its mana cost." The Attraction is chosen as the ability
/// resolves (CR 608.2d); without one to choose the card is only exiled. What follows is a delayed triggered ability of the
/// resolving one's controller (CR 603.7e): it lasts whatever becomes of Myra or of the counter.
fn put_the_card_on_the_midway(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let exiled = g.exile(card);
    let you = item.controller;
    let without_a_counter: Vec<Target> = g.permanents_of(you)
        .into_iter()
        .filter(|&id| g.chars(id).has_subtype(Subtype::Attraction) && g.obj(id).counters(CounterKind::Midway) == 0)
        .map(Target::Object)
        .collect();
    let label = "Choose an Attraction you control without a midway counter on it";
    let Some(Target::Object(attraction)) = choose::one_target(g, you, item.object, without_a_counter, label)? else { return Ok(()) };
    g.end_sentence();
    g.add_counters(attraction, CounterKind::Midway, 1);
    g.delayed_trigger_with(
        DelayedWhen::WatchingOnBattlefield,
        item.object,
        you,
        AbilityRef::delayed(item.ability.card, 0),
        Target::Object(attraction),
        &[exiled],
    );
    Ok(())
}

/// "Whenever you visit it" (CR 702.159a) of the Attraction watched, `me.source`: not when another player does.
fn you_visit_it(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::AttractionVisited { player, permanent, .. } if *player == me.controller && *permanent == me.source => Fired::PLAIN,
        _ => None,
    }
}

/// The ability triggers only while "the exiled card remains exiled" (the ruling of 2022-10-07).
fn the_card_remains_exiled(q: &dyn Query, _: &Asker) -> bool {
    !library::still_exiled(q, q.event_members()).is_empty()
}

/// "Copy the exiled card. You may cast the copy without paying its mana cost." (CR 707.12) A card no longer in exile is not copied.
fn copy_the_exiled_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    for card in library::still_exiled(g, g.event_objects(item)) {
        copy::may_cast_a_copy_without_paying(g, item.controller, card)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::you_cast_an_instant_or_sorcery_from_your_hand),
            attractions::open_an_attraction,
            "Whenever you cast an instant or sorcery spell from your hand, open an Attraction.",
        ),
        ability(
            cost("{X}").and(TAP),
            put_the_card_on_the_midway,
            "{X}, {T}: Exile target instant or sorcery card with mana value X from your graveyard and choose an Attraction you control that doesn't have a midway counter on it. Put a midway counter on it. For as long as that Attraction is on the battlefield, whenever you visit it, copy the exiled card. You may cast the copy without paying its mana cost.",
        )
        .targets(&[target(instant_or_sorcery_card_in_your_graveyard_with_mana_value_x)])
        .targets_after_x(),
    ],
    delayed: &[triggered(
        when_asked(EventMask::ATTRACTION_VISITED, you_visit_it),
        copy_the_exiled_card,
        "whenever you visit it, copy the exiled card. You may cast the copy without paying its mana cost.",
    )
    .condition(the_card_remains_exiled)],
    ..oracle::MYRA_THE_MAGNIFICENT
};
