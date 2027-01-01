use cantrip_api::*;
use cantrip_mechanics::{choose, effects, library, select, tokens, triggers};
use cantrip_oracle as oracle;

/// The 1/1 white Human creature token with ward {2} of chapter I.
pub static HUMAN_WITH_WARD: CardDef = CardDef {
    abilities: &[triggers::ward::<2>("Ward {2}")],
    text: "Ward {2}",
    ..tokens::HUMAN
};

/// The 4/4 white Alien Rhino creature token of chapter I.
pub static ALIEN_RHINO: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::White)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(4),
    toughness: Some(4),
    ..token!(Alien Rhino)
};

fn create_human_and_rhino(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (human, rhino, words) = (g.card_id(&HUMAN_WITH_WARD), g.card_id(&ALIEN_RHINO), g.words(item.object));
    g.create_tokens_worded(&[(human, item.controller), (rhino, item.controller)], false, None, words)?;
    Ok(())
}

fn investigate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::investigate(g, item.controller)
}

/// "A Doctor card", which may be left unfound (CR 701.23b).
const DOCTOR_CARD: select::Selection = select::Selection::of(select::up_to(1), &[select::subtype_card(Subtype::Doctor)]).called("Doctor");

const EXILE_BOTH: Question = Question::new(
    "Exile",
    "exile a Human you control and an artifact you control?",
    "If you do, you search your library for a Doctor card and put it onto the battlefield",
    "Exile them",
    "Don't",
);

/// "You may exile a Human you control and an artifact you control. If you do, search your library for a Doctor card, put it onto the
/// battlefield, then shuffle." (CR 608.2c-d, 118.12): two permanents, as one is not both, so it is offered only while a Human and another
/// permanent that is an artifact are there; nothing is exiled in part. The types are read through this card's text (CR 612.2).
fn may_exile_human_and_artifact(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let human = g.words(item.object).subtype(Subtype::Human);
    let yours: Vec<ObjectId> = g.permanents_of(you).into_iter().filter(|&id| g.can_exile(id)).collect();
    let artifacts: Vec<ObjectId> = yours.iter().copied().filter(|&id| g.chars(id).is(CardType::Artifact)).collect();
    // A Human that is the only artifact would leave no artifact to exile with it.
    let humans: Vec<ObjectId> =
        yours.into_iter().filter(|&id| g.chars(id).has_subtype(human) && artifacts.iter().any(|&other| other != id)).collect();
    if humans.is_empty() || !effects::ask_may(g, you, item.object, Purpose::Ask(&EXILE_BOTH))? {
        return Ok(());
    }
    let mut both = choose::select(g, you, item.object, Purpose::Exile, humans, select::cards(select::exactly(1)))?;
    let others: Vec<ObjectId> = artifacts.into_iter().filter(|id| !both.contains(id)).collect();
    both.extend(choose::select(g, you, item.object, Purpose::Exile, others, select::cards(select::exactly(1)))?);
    g.exile_all(&both);
    library::find_to_battlefield(g, you, item.object, DOCTOR_CARD, false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, create_human_and_rhino, "I \u{2014} Create a 1/1 white Human creature token with ward {2} and a 4/4 white Alien Rhino creature token."),
        chapter(2, investigate, "II \u{2014} Investigate."),
        chapter(3, may_exile_human_and_artifact, "III \u{2014} You may exile a Human you control and an artifact you control. If you do, search your library for a Doctor card, put it onto the battlefield, then shuffle."),
    ],
    ..oracle::FUGITIVE_OF_THE_JUDOON
};

pub static EXTRA: &[&CardDef] = &[&HUMAN_WITH_WARD, &ALIEN_RHINO, &tokens::CLUE];
