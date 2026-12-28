use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, tokens, triggers};
use cantrip_oracle as oracle;

/// The 1/1 blue and red Insect creature token with flying and haste (CR 111.4). Only The Locust God makes one, so it is kept here.
pub static INSECT: CardDef = CardDef {
    colors: Some(ColorSet(ColorSet::of(Color::Blue).0 | ColorSet::of(Color::Red).0)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    keywords: Keywords::of(&[Keyword::Flying, Keyword::Haste]),
    text: "Flying, haste",
    ..token!(Insect)
};

/// "Whenever you draw a card, create a 1/1 blue and red Insect creature token with flying and haste." Each card drawn is its
/// own draw and its own token (CR 121.2); a card put into the hand without being drawn is none (the ruling).
fn create_an_insect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &INSECT, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOU_DRAW_A_CARD,
            create_an_insect,
            "Whenever you draw a card, create a 1/1 blue and red Insect creature token with flying and haste.",
        ),
        ability(cost("{2}{U}{R}"), effects::draw_then_discard::<1, 1>, "{2}{U}{R}: Draw a card, then discard a card."),
        triggered(
            triggers::THIS_DIES,
            delayed::at_next_end_step_about_what_it_became::<0>,
            "When The Locust God dies, return it to its owner's hand at the beginning of the next end step.",
        ),
    ],
    delayed: &[delayed_trigger(delayed::return_carried_to_hand, "Return it to its owner's hand.")],
    ..oracle::THE_LOCUST_GOD
};

pub static EXTRA: &[&CardDef] = &[&INSECT];
