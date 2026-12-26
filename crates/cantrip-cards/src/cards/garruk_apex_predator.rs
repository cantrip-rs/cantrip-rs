use cantrip_api::*;
use cantrip_mechanics::{destroy_target, effects, pump, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Another target planeswalker" (CR 115.1, 109.5): any planeswalker but Garruk himself.
fn another_planeswalker(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    t != Target::Object(asker.source) && (targets::PLANESWALKER.filter)(q, asker, t)
}

/// The 3/3 black Beast creature token with deathtouch (CR 111.4).
pub static BEAST_DEATHTOUCH: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Black)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(3),
    toughness: Some(3),
    keywords: Keywords::of(&[Keyword::Deathtouch]),
    text: "Deathtouch",
    ..token!(Beast)
};

fn create_a_beast(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &BEAST_DEATHTOUCH, 1)?;
    Ok(())
}

/// "−3: Destroy target creature. You gain life equal to its toughness." (CR 608.2h): its toughness as it last was on the
/// battlefield, or as it is there if it was not destroyed.
fn destroy_and_gain_toughness(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    destroy_target(g, item, 0);
    g.end_sentence();
    effects::gain_life_equal_to_toughness_of(g, item.controller, creature)
}

/// "It gets +5/+5 and gains trample until end of turn": the attacking creature, one instruction.
fn attacker_gets_five_five_and_trample(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = item.subject.object().filter(|&id| g.is_on_battlefield(id)) else { return Ok(()) };
    instruction(g, |g| {
        pump(g, item.object, creature, 5, 5);
        effects::gain_until_end_of_turn(g, item.object, creature, Keyword::Trample);
    });
    Ok(())
}

/// The emblem is the opponent's, who is the "you" of its text (CR 114.2): it triggers for a creature attacking that player, not
/// for one attacking a planeswalker they control (CR 508.1b).
pub static EMBLEM: CardDef = CardDef {
    name: "Garruk, Apex Predator emblem",
    has_cost: false,
    text: "Whenever a creature attacks you, it gets +5/+5 and gains trample until end of turn.",
    abilities: &[triggered(
        triggers::CREATURE_ATTACKS_YOU,
        attacker_gets_five_five_and_trample,
        "Whenever a creature attacks you, it gets +5/+5 and gains trample until end of turn.",
    )],
    ..CardDef::BLANK
};

/// "−8: Target opponent gets an emblem with ..." (CR 114.2).
fn opponent_gets_emblem(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(opponent) = targets::player(g, item, 0) {
        tokens::create_emblem(g, opponent, &EMBLEM);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), effects::destroy_first_target, "+1: Destroy another target planeswalker.").targets(&[target(another_planeswalker)]),
        ability(loyalty(1), create_a_beast, "+1: Create a 3/3 black Beast creature token with deathtouch."),
        ability(loyalty(-3), destroy_and_gain_toughness, "\u{2212}3: Destroy target creature. You gain life equal to its toughness.")
            .targets(&[targets::CREATURE]),
        ability(
            loyalty(-8),
            opponent_gets_emblem,
            "\u{2212}8: Target opponent gets an emblem with \"Whenever a creature attacks you, it gets +5/+5 and gains trample until end of turn.\"",
        )
        .targets(&[targets::OPPONENT]),
    ],
    ..oracle::GARRUK_APEX_PREDATOR
};

pub static EXTRA: &[&CardDef] = &[&BEAST_DEATHTOUCH, &EMBLEM];
