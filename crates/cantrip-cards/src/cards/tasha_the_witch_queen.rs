use cantrip_api::*;
use cantrip_mechanics::{choose, effects, select, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Create a 3/3 black Demon creature token." (CR 111.1)
fn a_demon(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &DEMON, 1)?;
    Ok(())
}

/// "Instant or sorcery card from that player's graveyard" (CR 115.1): that of the opponent whose slot is being chosen.
fn instant_or_sorcery_card_in_that_players_graveyard(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!((t, q.slot_opponent()),
        (Target::Object(id), Some(opponent))
            if (q.chars(id).is(CardType::Instant) || q.chars(id).is(CardType::Sorcery))
                && q.obj(id).became.is_none()
                && q.obj(id).zone == Zone::graveyard(opponent))
}

const FOR_EACH_OPPONENT: TargetSpec = target(instant_or_sorcery_card_in_that_players_graveyard)
    .between(0, TargetSpec::EACH_OPPONENT)
    .labelled("Instant or sorcery card in {player}'s graveyard");

/// "Draw a card. For each opponent, exile up to one target instant or sorcery card from that player's graveyard and put a page counter
/// on it." (CR 608.2f, 122.1): exiled together and marked together; a card a replacement effect sent elsewhere gets no counter.
fn turn_the_pages(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw_a_card(g, item)?;
    let cards = targets::legal_objects(g, item);
    let mut exiled = g.exile_all(&cards);
    exiled.retain(|&id| g.obj(id).zone.is(ZoneKind::Exile));
    let puts: Vec<(ObjectId, CounterKind, i32)> = exiled.into_iter().map(|id| (id, CounterKind::Page, 1)).collect();
    g.add_counters_together(&puts);
    Ok(())
}

/// "You may cast a spell from among cards in exile with page counters on them without paying its mana cost." (CR 608.2g, 118.9): any
/// player's card, whoever put the counter there, cast as this resolves; an {X} in its cost is 0 (CR 107.3b). Nothing is asked when none
/// can be cast.
fn cast_from_the_pages(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let players: Vec<PlayerId> = g.state().apnap().collect();
    let paged: Vec<ObjectId> = players
        .into_iter()
        .flat_map(|player| g.state().zone(Zone::exile(player)).to_vec())
        .filter(|&card| g.obj(card).counters(CounterKind::Page) > 0)
        .collect();
    let castable = paged.into_iter().filter(|&card| !g.cast_ways_during_resolution(card).is_empty()).collect();
    let chosen = choose::select(g, you, item.object, Purpose::Cast, castable, select::cards(select::up_to(1)))?;
    if let Some(&chosen) = chosen.first() {
        let ways = g.cast_ways_during_resolution(chosen);
        let way = choose::cast_way(g, you, chosen, ways)?.map(|w| w.way);
        g.cast_during_resolution_as(chosen, CastTerms { instead: Some(ManaCost::ZERO), way, ..CastTerms::default() })?;
    }
    Ok(())
}

pub static DEMON: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Black)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(3),
    toughness: Some(3),
    ..token!(Demon)
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::YOU_CAST_A_SPELL_YOU_DONT_OWN, a_demon, "Whenever you cast a spell you don't own, create a 3/3 black Demon creature token."),
        ability(
            loyalty(1),
            turn_the_pages,
            "+1: Draw a card. For each opponent, exile up to one target instant or sorcery card from that player's graveyard and put a page counter on it.",
        )
        .targets(&[FOR_EACH_OPPONENT]),
        ability(
            loyalty(-3),
            cast_from_the_pages,
            "\u{2212}3: You may cast a spell from among cards in exile with page counters on them without paying its mana cost.",
        ),
    ],
    ..oracle::TASHA_THE_WITCH_QUEEN
};

pub static EXTRA: &[&CardDef] = &[&DEMON];
