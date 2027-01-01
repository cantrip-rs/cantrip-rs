use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "It's a Forest land. (It has no other types or abilities.)": what the creature is face down (CR 708.2a). Its only ability is the
/// Forest's own "{T}: Add {G}" (the ruling, CR 305.6), and a card with morph may be turned up for that cost (the ruling).
static FACE_DOWN_FOREST: CardDef = CardDef {
    types: TypeSet::of(&[CardType::Land]),
    subtypes: SubtypeSet::of(&[Subtype::Forest]),
    power: None,
    toughness: None,
    ..intrinsic::BARE
};

const RETURN_AS_A_FOREST: Question = Question::new(
    "ReturnAsFaceDownForest",
    "return it to the battlefield face down under its owner's control? It's a Forest land.",
    "Chosen as the ability resolves",
    "Return it",
    "Don't",
);

/// "You may return it to the battlefield face down under its owner's control" (CR 400.7, 708.3, 110.2a): the card the creature became in
/// the graveyard, if it is still there; every card of a merged creature (CR 731.3c), all together. Nothing is
/// asked where a Forest land can't enter (Worms of the Earth; CR 608.2d).
fn return_it_as_a_face_down_forest(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(died) = item.subject else { return Ok(()) };
    let cards: Vec<(ObjectId, PlayerId)> = g
        .found_all_after_move(died)
        .into_iter()
        .filter(|&card| g.obj(card).zone.is(ZoneKind::Graveyard))
        .map(|card| (card, g.obj(card).owner))
        .collect();
    let forest = g.card_id(&FACE_DOWN_FOREST);
    if cards.iter().any(|&(card, owner)| g.could_enter_face_down(card, owner, forest)) && effects::ask_may(g, item.controller, item.object, Purpose::Ask(&RETURN_AS_A_FOREST))? {
        g.put_all_onto_battlefield_face_down_as(&cards, forest)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ANOTHER_NONTOKEN_CREATURE_YOU_CONTROL_DIES_ABOUT_IT,
        return_it_as_a_face_down_forest,
        "Whenever another nontoken creature you control dies, you may return it to the battlefield face down under its owner's control. It's a Forest land. (It has no other types or abilities.)",
    )],
    ..oracle::YEDORA_GRAVE_GARDENER
};

pub static EXTRA: &[&CardDef] = &[&FACE_DOWN_FOREST];
