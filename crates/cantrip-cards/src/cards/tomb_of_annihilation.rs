use cantrip_api::*;
use cantrip_mechanics::{choose_from_hand, chosen_to_sacrifice, effects, players, tokens};

// The Tomb of Annihilation dungeon (CR 309): five rooms, the arrows between them, and each room's ability, which triggers as a
// venture marker moves into it (CR 309.4c). `Game::venture_into_the_dungeon` offers it and walks the marker (CR 701.49).

const DISCARD: Question = Question::new("DiscardInsteadOfLosingLife", "discard a card instead of losing 2 life?", "Otherwise you lose 2 life", "Discard a card", "Lose 2 life");
const SACRIFICE: Question = Question::new("SacrificeInsteadOfLosingLife", "sacrifice a creature, artifact, or land instead of losing 2 life?", "Otherwise you lose 2 life", "Sacrifice a permanent", "Lose 2 life");

/// "Each player [does something of their choice]": each in turn order from the active player adds what they chose (CR 101.4), and
/// then all of it happens together (`Game::together`).
fn each_player_chooses(g: &mut dyn Game, mut choose: impl FnMut(&mut dyn Game, PlayerId, &mut Vec<Together>) -> Result<(), Suspend>) -> Result<(), Suspend> {
    let players: Vec<PlayerId> = g.state().apnap().collect();
    let mut chosen = Vec::new();
    players::each_in_turn(g, &players, |g, player| choose(g, player, &mut chosen))?;
    g.together(&chosen);
    Ok(())
}

/// Room 1, Veils of Fear: a player with no card in hand loses the life (CR 608.2d).
fn veils_of_fear(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    each_player_chooses(g, |g, player, chosen| effects::choose_to_discard_a_card_or_lose_life(g, item.controller, player, item.object, &DISCARD, 2, chosen))
}

/// Room 2, Sandfall Cell: a player with no such permanent they can sacrifice loses the life (CR 101.2, 608.2d).
fn sandfall_cell(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    each_player_chooses(g, |g, player, chosen| {
        let theirs: Vec<ObjectId> = g.permanents_of(player).into_iter().filter(|&id| g.can_sacrifice(player, id) && a_creature_artifact_or_land(&g.chars(id))).collect();
        if theirs.is_empty() || !effects::ask_may(g, player, item.object, Purpose::Ask(&SACRIFICE))? {
            chosen.push(Together::Life { player, amount: -2 });
        } else {
            chosen.extend(chosen_to_sacrifice(g, player, item.object, 1, theirs)?.into_iter().map(|permanent| Together::Sacrifice { player, permanent }));
        }
        Ok(())
    })
}

fn a_creature_artifact_or_land(chars: &Chars) -> bool {
    [CardType::Creature, CardType::Artifact, CardType::Land].iter().any(|&t| chars.is(t))
}

/// Of `kinds`, how many can each be given a permanent of its own, of that kind, out of `permanents`: for the set of kinds that is
/// shortest of permanents, the kinds outside it and the permanents that fit one inside it (Hall's theorem).
fn kinds_filled(g: &dyn Game, kinds: &[CardType], permanents: &[ObjectId]) -> usize {
    (0..1_usize << kinds.len())
        .map(|set| {
            let in_set = |id: ObjectId| kinds.iter().enumerate().any(|(i, &kind)| set >> i & 1 == 1 && g.chars(id).is(kind));
            kinds.len() - set.count_ones() as usize + permanents.iter().filter(|&&id| in_set(id)).count()
        })
        .min()
        .unwrap_or(0)
}

/// Room 3, Oubliette: the card, then a creature, an artifact and a land, each another permanent (CR 701.21a), chosen in that
/// order and given up at once. What the player doesn't have is left out, but they do as much as they can (CR 101.3): a permanent
/// can't be chosen for one kind when that leaves another without one it could have had.
fn oubliette(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let player = item.controller;
    let mut parts: Vec<Together> = choose_from_hand(g, player, item.object, 1)?.into_iter().map(|card| Together::Discard { card }).collect();
    let mut left: Vec<ObjectId> = g.permanents_of(player).into_iter().filter(|&id| g.can_sacrifice(player, id)).collect();
    let mut kinds: &[CardType] = &[CardType::Creature, CardType::Artifact, CardType::Land];
    while let Some((&kind, rest)) = kinds.split_first() {
        let most = kinds_filled(g, kinds, &left);
        let leaves_the_most = |id: ObjectId| {
            let others: Vec<ObjectId> = left.iter().copied().filter(|&other| other != id).collect();
            1 + kinds_filled(g, rest, &others) == most
        };
        let theirs = left.iter().copied().filter(|&id| g.chars(id).is(kind) && leaves_the_most(id)).collect();
        let chosen = chosen_to_sacrifice(g, player, item.object, 1, theirs)?;
        left.retain(|id| !chosen.contains(id));
        parts.extend(chosen.into_iter().map(|permanent| Together::Sacrifice { player, permanent }));
        kinds = rest;
    }
    g.together(&parts);
    Ok(())
}

/// The Atropal, named by the room that makes it (CR 111.4).
pub static THE_ATROPAL: CardDef = CardDef {
    name: "The Atropal",
    has_cost: false,
    colors: Some(ColorSet::of(Color::Black)),
    types: TypeSet::of(&[CardType::Creature]),
    supertypes: Supertypes { basic: false, legendary: true, snow: false, world: false },
    subtypes: SubtypeSet::of(&[Subtype::God, Subtype::Horror]),
    power: Some(4),
    toughness: Some(4),
    keywords: Keywords::of(&[Keyword::Deathtouch]),
    text: "Deathtouch",
    ..CardDef::BLANK
};

/// Room 4, Cradle of the Death God.
fn cradle_of_the_death_god(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &THE_ATROPAL, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    name: "Tomb of Annihilation",
    types: TypeSet::of(&[CardType::Dungeon]),
    has_cost: false,
    dungeon: &[&[1, 3], &[2], &[4], &[4], &[]],
    abilities: &[
        delayed_trigger(effects::each_player_loses_life::<1>, "Each player loses 1 life."),
        delayed_trigger(veils_of_fear, "Each player loses 2 life unless they discard a card."),
        delayed_trigger(sandfall_cell, "Each player loses 2 life unless they sacrifice a creature, artifact, or land of their choice."),
        delayed_trigger(oubliette, "Discard a card and sacrifice a creature, an artifact, and a land."),
        delayed_trigger(cradle_of_the_death_god, "Create The Atropal, a legendary 4/4 black God Horror creature token with deathtouch."),
    ],
    labels: &[
        "Trapped Entry \u{2014} Each player loses 1 life.",
        "Veils of Fear \u{2014} Each player loses 2 life unless they discard a card.",
        "Sandfall Cell \u{2014} Each player loses 2 life unless they sacrifice a creature, artifact, or land of their choice.",
        "Oubliette \u{2014} Discard a card and sacrifice a creature, an artifact, and a land.",
        "Cradle of the Death God \u{2014} Create The Atropal, a legendary 4/4 black God Horror creature token with deathtouch.",
    ],
    ..CardDef::BLANK
};

pub static EXTRA: &[&CardDef] = &[&THE_ATROPAL];
