use cantrip_api::*;
use cantrip_mechanics::{choose, effects, select, targets};
use cantrip_oracle as oracle;

fn target_becomes_a_5_5_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(artifact) = targets::object(g, item, 0) else { return Ok(()) };
    let until = Duration::UntilNextTurnOf(item.controller);
    instruction(g, |g| {
        g.add_effect(item.object, artifact, EffectKind::AddTypes(TypeSet::of(&[CardType::Creature])), until);
        g.add_effect(item.object, artifact, EffectKind::SetPt(5, 5), until);
    });
    Ok(())
}

/// What each of the cards is while face down (CR 708.2a): a 5/5 artifact creature with no name, mana cost, color, subtype or text. It
/// can be turned face up for its morph or disguise cost as any face-down permanent can (CR 702.37e, 702.168d).
static FACE_DOWN_CARD: CardDef = CardDef {
    types: TypeSet::of(&[CardType::Artifact, CardType::Creature]),
    power: Some(5),
    toughness: Some(5),
    ..intrinsic::BARE
};

/// "Put any number of cards from your hand onto the battlefield face down" (CR 708.3): cards of any type, instants and sorceries among
/// them (the ruling).
fn put_any_number_face_down(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let hand = g.state().zone(Zone::hand(you)).to_vec();
    let chosen = choose::select_whether_or_not_it_can_enter(g, you, item.object, Purpose::PutOntoBattlefield, hand, select::cards(select::ANY_NUMBER))?;
    let values = g.card_id(&FACE_DOWN_CARD);
    let under: Vec<(ObjectId, PlayerId)> = chosen.into_iter().map(|card| (card, you)).collect();
    g.put_all_onto_battlefield_face_down_as(&under, values)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), |g, item| effects::draw(g, item, 1), "+1: Draw a card."),
        ability(
            loyalty(0),
            target_becomes_a_5_5_creature,
            "0: Until your next turn, target artifact you control becomes a 5/5 creature in addition to its other types.",
        )
        .targets(&[targets::ARTIFACT_YOU_CONTROL]),
        ability(
            loyalty(-7),
            put_any_number_face_down,
            "\u{2212}7: Put any number of cards from your hand onto the battlefield face down. They're 5/5 artifact creatures.",
        ),
    ],
    ..oracle::TEZZERET_CRUEL_MACHINIST
};

pub static EXTRA: &[&CardDef] = &[&FACE_DOWN_CARD];
