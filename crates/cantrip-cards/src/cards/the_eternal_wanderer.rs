use cantrip_api::*;
use cantrip_mechanics::{choose, delayed, select, targets, tokens};
use cantrip_oracle as oracle;

/// "No more than one creature can attack The Eternal Wanderer each combat" (CR 508.1c): a cap of one on the attackers of this
/// permanent, and on no other player or planeswalker.
fn one_attacker_attacks_this(_: &dyn Query, asker: &Asker, target: Target) -> Option<u32> {
    (target == Target::Object(asker.source)).then_some(1)
}

/// "Exile up to one target artifact or creature. Return that card to the battlefield under its owner's control at the beginning of
/// that player's next end step." (CR 603.7): "that player" is the card's owner, whose next end step it waits for. An exiled token
/// is no card and does not return (CR 111.7).
fn exile_until_its_owners_next_end_step(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(object) = targets::object(g, item, 0) else { return Ok(()) };
    let exiled: Vec<ObjectId> = g.exile_all(&[object]).into_iter().filter(|&card| g.obj(card).zone.is(ZoneKind::Exile)).collect();
    let Some(&card) = exiled.first() else { return Ok(()) };
    let when = DelayedWhen::Step { step: Step::End, on_turn_of: Some(g.obj(card).owner) };
    g.delayed_trigger_about(when, item.object, item.controller, AbilityRef::delayed(item.ability.card, 0), &exiled);
    Ok(())
}

/// The 2/2 white Samurai creature token with double strike (CR 111.1, 111.4). No other card makes it yet.
pub static SAMURAI_DOUBLE_STRIKE: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::White)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(2),
    keywords: Keywords::of(&[Keyword::DoubleStrike]),
    text: "Double strike",
    ..token!(Samurai)
};

fn create_a_samurai(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &SAMURAI_DOUBLE_STRIKE, 1)?;
    Ok(())
}

/// "For each player, choose a creature that player controls. Each player sacrifices all creatures they control not chosen this way."
/// (CR 608.2d, 701.21a, 101.4): this ability's controller makes every choice, in turn order and without targeting, before anything
/// is sacrificed; then every player's others are sacrificed at once.
fn keep_one_creature_each(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut doomed: Vec<(PlayerId, ObjectId)> = Vec::new();
    for player in g.state().apnap().collect::<Vec<_>>() {
        let creatures: Vec<ObjectId> = g.permanents_of(player).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
        let kept = choose::select(g, item.controller, item.object, Purpose::Keep, creatures.clone(), select::cards(select::exactly(1)))?;
        doomed.extend(creatures.into_iter().filter(|id| !kept.contains(id)).map(|id| (player, id)));
    }
    g.sacrifice_each(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    attack_limits: &[one_attacker_attacks_this],
    abilities: &[
        ability(
            loyalty(1),
            exile_until_its_owners_next_end_step,
            "+1: Exile up to one target artifact or creature. Return that card to the battlefield under its owner's control at the beginning of that player's next end step.",
        )
        .targets(&[targets::ARTIFACT_OR_CREATURE.optional()]),
        ability(loyalty(0), create_a_samurai, "0: Create a 2/2 white Samurai creature token with double strike."),
        ability(
            loyalty(-4),
            keep_one_creature_each,
            "\u{2212}4: For each player, choose a creature that player controls. Each player sacrifices all creatures they control not chosen this way.",
        ),
    ],
    delayed: &[delayed_trigger(
        delayed::return_exiled_to_battlefield,
        "Return that card to the battlefield under its owner's control at the beginning of that player's next end step.",
    )],
    ..oracle::THE_ETERNAL_WANDERER
};

pub static EXTRA: &[&CardDef] = &[&SAMURAI_DOUBLE_STRIKE];
