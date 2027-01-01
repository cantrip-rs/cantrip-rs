use cantrip_api::*;
use cantrip_mechanics::{copy, effects, morph, triggers};
use cantrip_oracle as oracle;

const COPY_AS_ENTERS: Question = Question::new(
    "CopyAsEnters",
    "become a copy of another creature until turned face down?",
    "You choose what it copies next. If you don't, it enters as itself",
    "Choose a creature",
    "Enter as itself",
);

const COPY_AS_TURNED_FACE_UP: Question = Question::new(
    "Copy",
    "become a copy of another creature until turned face down?",
    "You choose what it copies next. If you don't, it is turned face up as itself",
    "Choose a creature",
    "Be itself",
);

const TURN_FACE_DOWN: Question = Question::new("TurnFaceDown", "turn this creature face down?", "", "Turn it face down", "Leave it");

/// "You may turn this creature face down" (CR 708.2a): the copy it is ends with that (`Duration::UntilTurnedFaceDown`).
fn may_turn_this_face_down(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::ask_may_this_card(g, item, Purpose::Ask(&TURN_FACE_DOWN))? { morph::turn_this_face_down(g, item) } else { Ok(()) }
}

/// The ability the copy's exception adds (CR 707.9a). Not a card anyone plays: a definition for the exception's ability to be referred
/// to by.
pub static EXCEPTION: CardDef = CardDef {
    name: "Vesuvan Shapeshifter (copy exception)",
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        may_turn_this_face_down,
        "At the beginning of your upkeep, you may turn this creature face down.",
    )],
    ..CardDef::BLANK
};

/// "Except it has" the ability of `EXCEPTION`.
fn with_exception(q: &dyn Query, copied: Copiable) -> Copiable {
    copied.with_ability(AbilityRef { card: q.card_id(&EXCEPTION), index: 0 })
}

/// "As this creature enters, you may choose another creature. If you do, until this creature is turned face down, it becomes a copy of
/// that creature" (CR 614.1c, 707.5).
fn copy_as_it_enters(g: &mut dyn Game, entry: &mut Entering) -> Result<(), Suspend> {
    let creatures = copy::others_on_the_battlefield(g, entry, |c| c.is(CardType::Creature));
    let also = CopyAlso { lasts: CopyLasts::UntilTurnedFaceDown, ..CopyAlso::NONE };
    copy::enter_as_copy_and(g, entry, &creatures, with_exception, also, &COPY_AS_ENTERS).map(|_| ())
}

/// The same as it is turned face up (CR 708.11), when the copied creature's own "as this is turned face up" abilities apply next.
fn copy_as_it_turns_up(g: &mut dyn Game, asker: &Asker) {
    let this = asker.source;
    let creatures: Vec<ObjectId> =
        g.state().battlefield().iter().copied().filter(|&id| id != this && g.chars(id).is(CardType::Creature)).collect();
    let Ok(Some(chosen)) = copy::choose_copy_of_one_of(g, asker.controller, this, &creatures, &COPY_AS_TURNED_FACE_UP) else { return };
    let copied = g.copiable_values(chosen);
    let values = with_exception(g, copied);
    g.become_copy(this, this, copied, values, Duration::UntilTurnedFaceDown);
}

pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{1}{U}")), "Morph {1}{U}")],
    enters_as_copy: Some(copy_as_it_enters),
    as_turned_face_up: Some(copy_as_it_turns_up),
    ..oracle::VESUVAN_SHAPESHIFTER
};

pub static EXTRA: &[&CardDef] = &[&EXCEPTION];
