use cantrip_api::*;
use cantrip_mechanics::{choose, effects, library, select, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Put a ghostform counter on up to one target nontoken creature. It gains [the ability]" (CR 122.1, 611.2a, 613.1f): the ability is the
/// creature's own for as long as it stays on the battlefield, with the counter or without it (the ruling), so whoever controls the creature
/// controls the trigger.
fn give_ghostform(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_counters(creature, CounterKind::Ghostform, 1);
    g.end_sentence();
    g.add_effect(item.object, creature, EffectKind::AddAbility(AbilityRef::delayed(item.ability.card, 0)), Duration::Indefinite);
    Ok(())
}

fn return_it_and_create_a_spirit(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_what_it_became_to_hand(g, item)?;
    tokens::create(g, item.controller, &tokens::WHITE_FLYING_SPIRIT, 1)?;
    Ok(())
}

fn make_emblem(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_emblem(g, item.controller, &EMBLEM);
    Ok(())
}

// --- The emblem ---------------------------------------------------------------------------------------------------

/// The ways `card` could be cast now as a legendary spell: only the face being cast is judged (CR 709.3b, 712.6a).
fn legendary_ways(g: &mut dyn Game, card: ObjectId) -> Vec<CastWay> {
    g.cast_ways_during_resolution(card).into_iter().filter(|way| g.card(way.face).supertypes.legendary).collect()
}

/// "You may cast a legendary spell from your hand, from your graveyard, or from among cards you own in exile without paying its mana cost"
/// (CR 608.2g, 118.9): one spell, cast as this resolves, an {X} in its cost being 0 (CR 107.3b). A card exiled face down is offered only to a
/// player who may look at it (CR 406.3, the ruling). The whole hand is shown, so that being asked tells nobody what is in it.
fn cast_a_legendary_spell(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let hand = g.state().zone(Zone::hand(you)).to_vec();
    let graveyard: Vec<ObjectId> = g.state().graveyard_cards(you).collect();
    let exile: Vec<ObjectId> = g.state().zone(Zone::exile(you)).iter().copied().filter(|&card| library::may_look_at_exiled(g, you, card)).collect();
    let mut shown = hand.clone();
    let mut castable: Vec<ObjectId> = Vec::new();
    for card in hand.into_iter().chain(graveyard).chain(exile) {
        if !legendary_ways(g, card).is_empty() {
            castable.push(card);
            if !shown.contains(&card) {
                shown.push(card);
            }
        }
    }
    let rule = Selection::listed(select::up_to(1), &shown, castable);
    let Some(&card) = choose::select(g, you, item.object, Purpose::CastFree, shown, rule)?.first() else { return Ok(()) };
    let ways = legendary_ways(g, card);
    if let Some(way) = choose::cast_way(g, you, card, ways)? {
        g.cast_during_resolution_as(card, CastTerms { instead: Some(ManaCost::ZERO), way: Some(way.way), ..CastTerms::default() })?;
    }
    Ok(())
}

pub static EMBLEM: CardDef = CardDef {
    name: "Kaya the Inexorable emblem",
    has_cost: false,
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        cast_a_legendary_spell,
        "At the beginning of your upkeep, you may cast a legendary spell from your hand, from your graveyard, or from among cards you own in exile without paying its mana cost.",
    )],
    text: "At the beginning of your upkeep, you may cast a legendary spell from your hand, from your graveyard, or from among cards you own in exile without paying its mana cost.",
    ..CardDef::BLANK
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            loyalty(1),
            give_ghostform,
            "+1: Put a ghostform counter on up to one target nontoken creature. It gains \"When this creature dies or is put into exile, return it to its owner's hand and create a 1/1 white Spirit creature token with flying.\"",
        )
        .targets(&[targets::NONTOKEN_CREATURE.optional()]),
        ability(loyalty(-3), effects::exile_first_target, "\u{2212}3: Exile target nonland permanent.").targets(&[targets::NONLAND_PERMANENT]),
        ability(
            loyalty(-7),
            make_emblem,
            "\u{2212}7: You get an emblem with \"At the beginning of your upkeep, you may cast a legendary spell from your hand, from your graveyard, or from among cards you own in exile without paying its mana cost.\"",
        ),
    ],
    delayed: &[triggered(
        triggers::THIS_DIES_OR_IS_EXILED,
        return_it_and_create_a_spirit,
        "When this creature dies or is put into exile, return it to its owner's hand and create a 1/1 white Spirit creature token with flying.",
    )],
    ..oracle::KAYA_THE_INEXORABLE
};

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_FLYING_SPIRIT, &EMBLEM];
