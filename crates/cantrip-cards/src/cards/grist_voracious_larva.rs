use cantrip_api::*;
use cantrip_mechanics::{copy, effects, exile_and_return_transformed, targets, tokens, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("Pay", "pay {cost} to exile Grist and return it transformed?", "", "Pay {cost}", "Don't pay");

/// "Whenever Grist or another creature you control enters, if it entered from your graveyard or you cast it from your graveyard" (CR
/// 603.4): Grist itself whatever it is as it enters.
fn yours_enters_from_your_graveyard(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::ZoneChange { new, .. } = *event else { return None };
    let fired = triggers::a_permanent_enters_from_your_graveyard(q, me, event)?;
    (new == me.source || (q.chars(new).is(CardType::Creature) && q.controller(new) == me.controller)).then_some(fired)
}

/// "You may pay {G}. If you do, exile Grist, then return it to the battlefield transformed under its owner's control." (CR 118.12,
/// 712.14a): the "if" is asked again first (CR 603.4). Nothing returns of a Grist that has left meanwhile (CR 400.7).
fn pay_to_transform(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = item.subject.object() else { return Ok(()) };
    if !triggers::entered_or_was_cast_from_graveyard_of(g, item.controller, creature) {
        return Ok(());
    }
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{G}"), &PAY)? {
        let owner = g.obj(item.object).owner;
        exile_and_return_transformed(g, item.object, owner)?;
    }
    Ok(())
}

// --- Grist, the Plague Swarm ----------------------------------------------------------------------------------------

/// "+1: Create a 1/1 black and green Insect creature token, then mill two cards. Put a deathtouch counter on the token if a black card
/// was milled this way." (CR 111.4, 701.17a, 122.1b).
fn insect_and_mill_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let insects = tokens::create(g, item.controller, &tokens::INSECT_BLACK_GREEN, 1)?;
    let milled = g.mill_result(item.controller, 2).milled;
    g.end_sentence();
    let black = g.words(item.object).color(Color::Black);
    if milled.iter().any(|&card| g.chars(card).colors.has(black)) {
        effects::counters_on_each(g, &insects, CounterKind::Deathtouch, 1);
    }
    Ok(())
}

/// "−6: For each creature card in your graveyard, create a token that's a copy of it, except it's a 1/1 black and green Insect." (CR
/// 707.2, 707.9b, 205.1a): Insect instead of the card's creature types, black and green instead of its colors. They enter together.
fn copy_your_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let black_and_green = ColorSet(ColorSet::of(Color::Black).0 | ColorSet::of(Color::Green).0);
    let cards: Vec<ObjectId> = g.state().graveyard_cards(you).filter(|&card| g.chars(card).is(CardType::Creature)).collect();
    let copies: Vec<(Copiable, PlayerId)> =
        cards.into_iter().map(|card| (copy::copy_except_its_a(g, item.object, card, Subtype::Insect, black_and_green, 1, 1), you)).collect();
    g.create_token_copies_together(&copies)?;
    Ok(())
}

pub static BACK: CardDef = CardDef {
    abilities: &[
        ability(
            loyalty(1),
            insect_and_mill_two,
            "+1: Create a 1/1 black and green Insect creature token, then mill two cards. Put a deathtouch counter on the token if a black card was milled this way.",
        ),
        ability(loyalty(-2), effects::destroy_first_target, "\u{2212}2: Destroy target artifact or enchantment.")
            .targets(&[targets::ARTIFACT_OR_ENCHANTMENT]),
        ability(
            loyalty(-6),
            copy_your_graveyard,
            "\u{2212}6: For each creature card in your graveyard, create a token that's a copy of it, except it's a 1/1 black and green Insect.",
        ),
    ],
    ..oracle::GRIST_THE_PLAGUE_SWARM
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, yours_enters_from_your_graveyard),
        pay_to_transform,
        "Whenever Grist or another creature you control enters, if it entered from your graveyard or you cast it from your graveyard, you may pay {G}. If you do, exile Grist, then return it to the battlefield transformed under its owner's control.",
    )],
    back: Some(&BACK),
    ..oracle::GRIST_VORACIOUS_LARVA
};

pub static EXTRA: &[&CardDef] = &[&tokens::INSECT_BLACK_GREEN];
