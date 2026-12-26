use cantrip_api::*;
use cantrip_mechanics::{disguise, triggers};
use cantrip_oracle as oracle;

/// The 0/0 green Ooze creature token with trample it makes (CR 111.4).
pub static OOZE: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Green)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(0),
    toughness: Some(0),
    keywords: Keywords::of(&[Keyword::Trample]),
    text: "Trample",
    ..token!(Ooze)
};

/// "Create a 0/0 green Ooze creature token with trample. The token enters with X +1/+1 counters on it, where X is the number of other
/// creatures you control." (CR 111.1, 122.6, 614.1c): the counters are on it as it enters, and the creatures other than the token are the
/// ones there before it, this one among them.
fn create_an_ooze(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let others = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).count();
    let ooze = g.card_id(&OOZE);
    let words = g.words(item.object);
    g.create_tokens_with_counters(ooze, item.controller, 1, false, &[(CounterKind::PlusOne, others as i32)], words)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    ways: &[disguise::way(Cost::mana(mana("{3}{G}")), "Disguise {3}{G}")],
    abilities: &[triggered(
        when_asked(EventMask::TURNED_FACE_UP, triggers::this_or_another_creature_you_control_turned_face_up),
        create_an_ooze,
        "Whenever this creature or another creature you control is turned face up, create a 0/0 green Ooze creature token with trample. The token enters with X +1/+1 counters on it, where X is the number of other creatures you control.",
    )],
    ..oracle::PRINTLIFTER_OOZE
};

pub static EXTRA: &[&CardDef] = &[&OOZE];
