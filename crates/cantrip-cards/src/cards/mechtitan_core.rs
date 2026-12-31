use cantrip_api::*;
use cantrip_mechanics::{crew::crew, tokens};
use cantrip_oracle as oracle;

/// Mechtitan, a legendary 10/10 Construct artifact creature token with flying, vigilance, trample, lifelink, and haste that's all
/// colors (CR 111.4, 105.2).
pub static MECHTITAN: CardDef = CardDef {
    name: "Mechtitan",
    types: TypeSet::of(&[CardType::Artifact, CardType::Creature]),
    subtypes: SubtypeSet::of(&[Subtype::Construct]),
    supertypes: Supertypes { legendary: true, basic: false, snow: false, world: false },
    colors: Some(ColorSet(
        ColorSet::of(Color::White).0 | ColorSet::of(Color::Blue).0 | ColorSet::of(Color::Black).0 | ColorSet::of(Color::Red).0 | ColorSet::of(Color::Green).0,
    )),
    keywords: Keywords::of(&[Keyword::Flying, Keyword::Vigilance, Keyword::Trample, Keyword::Lifelink, Keyword::Haste]),
    has_cost: false,
    power: Some(10),
    toughness: Some(10),
    ..CardDef::BLANK
};

/// "Four other artifact creatures and/or Vehicles you control" (CR 109.5): each permanent is one of the four however many of the
/// kinds it is; an artifact creature needs both types, a Vehicle need not be a creature.
fn other_artifact_creature_or_vehicle(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    let c = q.chars(id);
    id != asker.source
        && q.controller(id) == asker.controller
        && ((c.is(CardType::Artifact) && c.is(CardType::Creature)) || c.has_subtype(Subtype::Vehicle))
}

/// "Create Mechtitan ... When that token leaves the battlefield, return all cards exiled with this Vehicle except this card to
/// the battlefield tapped under their owners' control." (CR 603.7c, 607.2a): the delayed ability watches the tokens made (two
/// under Doubling Season: the first to leave triggers it, CR 603.7b) and carries this activation's exiled cards beside them,
/// which are never on the battlefield and so never what triggers it.
fn create_mechtitan(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let this_card = g.found_all_after_move(item.object);
    let exiled: Vec<ObjectId> = g.exiled_with(g.linked(item)).into_iter().filter(|card| !this_card.contains(card)).collect();
    let mut about = tokens::create(g, item.controller, &MECHTITAN, 1)?;
    g.end_sentence();
    about.extend(exiled);
    g.delayed_trigger_about(DelayedWhen::AnyOfObjectsLeaves, item.object, item.controller, AbilityRef::delayed(item.ability.card, 0), &about);
    Ok(())
}

/// "Return [them] to the battlefield tapped under their owners' control" (CR 400.7, 110.2a): those still the cards in exile,
/// all at once.
fn return_the_exiled_cards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards: Vec<(ObjectId, PlayerId, bool)> = g
        .event_objects(item)
        .iter()
        .copied()
        .filter(|&id| is_live(g, id) && g.obj(id).zone.is(ZoneKind::Exile))
        .map(|id| (id, g.obj(id).owner, true))
        .collect();
    g.put_all_onto_battlefield_as(&cards)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{5}").and(EXILE_THIS.along_with(exile_permanents(4, other_artifact_creature_or_vehicle))),
            create_mechtitan,
            "{5}, Exile this Vehicle and four other artifact creatures and/or Vehicles you control: Create Mechtitan, a legendary 10/10 Construct artifact creature token with flying, vigilance, trample, lifelink, and haste that's all colors. When that token leaves the battlefield, return all cards exiled with this Vehicle except this card to the battlefield tapped under their owners' control.",
        ),
        crew(2, "Crew 2"),
    ],
    delayed: &[delayed_trigger(return_the_exiled_cards, "When that token leaves the battlefield, return all cards exiled with this Vehicle except this card to the battlefield tapped under their owners' control.")],
    ..oracle::MECHTITAN_CORE
};

pub static EXTRA: &[&CardDef] = &[&MECHTITAN];
