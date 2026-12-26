use cantrip_api::*;
use cantrip_mechanics::{statics, targets, tokens};
use cantrip_oracle as oracle;

/// "Target creatures and/or other planeswalkers" (CR 115.1): any creature, Sorin too if he is one, or a planeswalker other than him.
fn creature_or_other_planeswalker(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id)
        if q.is_on_battlefield(id) && (q.chars(id).is(CardType::Creature) || q.chars(id).is(CardType::Planeswalker) && id != asker.source))
}

/// "Create a 1/1 black Vampire creature token with lifelink." (CR 111.1)
fn a_vampire(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &VAMPIRE, 1)?;
    Ok(())
}

fn emblem(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_emblem(g, item.controller, &EMBLEM);
    Ok(())
}

/// "Destroy up to three target creatures and/or other planeswalkers. Return each card put into a graveyard this way to the battlefield
/// under your control." (CR 701.8a, 608.2c): destroyed together, and of what they became the cards in a graveyard return together; a
/// token is no card (CR 111.7), and one a replacement effect sent elsewhere was not put into a graveyard.
fn seize_the_fallen(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let doomed = targets::legal_objects(g, item);
    let destroyed = g.destroy_all(&doomed);
    let returning: Vec<(ObjectId, PlayerId)> = destroyed
        .into_objects()
        .into_iter()
        .filter(|&id| !g.obj(id).token && g.obj(id).zone.is(ZoneKind::Graveyard))
        .map(|id| (id, item.controller))
        .collect();
    g.put_all_onto_battlefield(&returning)?;
    Ok(())
}

pub static VAMPIRE: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Black)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    keywords: Keywords::of(&[Keyword::Lifelink]),
    text: "Lifelink",
    ..token!(Vampire)
};

pub static EMBLEM: CardDef = CardDef {
    name: "Sorin, Lord of Innistrad emblem",
    has_cost: false,
    statics: &[static_ability(Layer::PtModify, statics::your_creatures, statics::plus_pt::<1, 0>, "Creatures you control get +1/+0.")],
    text: "Creatures you control get +1/+0.",
    ..CardDef::BLANK
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), a_vampire, "+1: Create a 1/1 black Vampire creature token with lifelink."),
        ability(loyalty(-2), emblem, "\u{2212}2: You get an emblem with \"Creatures you control get +1/+0.\""),
        ability(
            loyalty(-6),
            seize_the_fallen,
            "\u{2212}6: Destroy up to three target creatures and/or other planeswalkers. Return each card put into a graveyard this way to the battlefield under your control.",
        )
        .targets(&[target(creature_or_other_planeswalker).between(0, 3)]),
    ],
    ..oracle::SORIN_LORD_OF_INNISTRAD
};

pub static EXTRA: &[&CardDef] = &[&VAMPIRE, &EMBLEM];
