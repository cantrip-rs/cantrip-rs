use cantrip_api::*;
use cantrip_mechanics::{targets, tokens};
use cantrip_oracle as oracle;

const ONE_AND_TWO: &str = "I, II \u{2014} For each player, exile up to one target non-Saga, nonland permanent that player controls until this Saga leaves the battlefield.";

fn non_saga_nonland(q: &dyn Query, id: ObjectId) -> bool {
    let chars = q.chars(id);
    !chars.is(CardType::Land) && !chars.has_subtype(Subtype::Saga)
}

fn yours(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::permanent(q, id) && q.controller(id) == asker.controller && non_saga_nonland(q, id))
}

fn the_slots_opponents(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::controlled_by_slot_opponent(q, id) && non_saga_nonland(q, id))
}

/// "For each player" is the controller (a slot of their own) and each opponent (a slot each, in seat order) (CR 601.2c, 115.1).
const YOUR_OWN: TargetSpec = target(yours).between(0, 1).labelled("Permanent you control to exile");
const FOR_EACH_OPPONENT: TargetSpec =
    target(the_slots_opponents).between(0, TargetSpec::EACH_OPPONENT).labelled("Permanent {player} controls to exile");

/// The targets still legal are exiled together until this Saga leaves the battlefield (CR 610.3, 607.2a), and nothing is
/// exiled if it already has (CR 610.3b, the ruling).
fn exile_until_this_saga_leaves(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let objects = targets::legal_objects(g, item);
    g.exile_with(&objects, g.linked(item), true);
    Ok(())
}

/// Avacyn, the legendary 8/8 white Angel creature token with flying, vigilance and indestructible (CR 111.4, 205.4a).
static AVACYN: CardDef = CardDef {
    name: "Avacyn",
    has_cost: false,
    colors: Some(ColorSet::of(Color::White)),
    types: TypeSet::of(&[CardType::Creature]),
    supertypes: Supertypes { basic: false, legendary: true, snow: false, world: false },
    subtypes: SubtypeSet::of(&[Subtype::Angel]),
    power: Some(8),
    toughness: Some(8),
    keywords: Keywords::of(&[Keyword::Flying, Keyword::Vigilance, Keyword::Indestructible]),
    ..CardDef::BLANK
};

fn create_avacyn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &AVACYN, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, exile_until_this_saga_leaves, ONE_AND_TWO).targets(&[YOUR_OWN, FOR_EACH_OPPONENT]),
        chapter(2, exile_until_this_saga_leaves, ONE_AND_TWO).targets(&[YOUR_OWN, FOR_EACH_OPPONENT]),
        chapter(3, create_avacyn, "III \u{2014} Create Avacyn, a legendary 8/8 white Angel creature token with flying, vigilance, and indestructible."),
    ],
    ..oracle::BATTLE_AT_THE_HELVAULT
};

pub static EXTRA: &[&CardDef] = &[&AVACYN];
