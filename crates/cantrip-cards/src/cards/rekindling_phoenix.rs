use cantrip_api::*;
use cantrip_mechanics::{haste_until_end_of_turn, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// The 0/1 red Elemental creature token that brings the Phoenix back (CR 111.4).
pub static ELEMENTAL: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Red)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(0),
    toughness: Some(1),
    text: REKINDLE,
    abilities: &[triggered(triggers::YOUR_UPKEEP, rekindle, REKINDLE).targets(&[target(card_named_rekindling_phoenix_in_your_graveyard)])],
    ..token!(Elemental)
};

const REKINDLE: &str = "At the beginning of your upkeep, sacrifice this token and return target card named Rekindling Phoenix from your graveyard to the battlefield. It gains haste until end of turn.";

/// Any card of that name (CR 201.2a), whatever card made the token (the ruling).
fn card_named_rekindling_phoenix_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if q.obj(id).zone == Zone::graveyard(asker.controller) && q.chars(id).name == oracle::REKINDLING_PHOENIX.name)
}

/// The card returns though the token is gone or can't be sacrificed, but with the card gone nothing happens and the token stays
/// (CR 608.2b).
fn rekindle(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    g.sacrifice(item.controller, &[item.object]);
    let returned = g.put_onto_battlefield(card, item.controller, false)?;
    g.end_sentence();
    haste_until_end_of_turn(g, item.object, returned);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        |g, item| tokens::create(g, item.controller, &ELEMENTAL, 1).map(drop),
        "When this creature dies, create a 0/1 red Elemental creature token with \"At the beginning of your upkeep, sacrifice this token and return target card named Rekindling Phoenix from your graveyard to the battlefield. It gains haste until end of turn.\"",
    )],
    ..oracle::REKINDLING_PHOENIX
};

pub static EXTRA: &[&CardDef] = &[&ELEMENTAL];
