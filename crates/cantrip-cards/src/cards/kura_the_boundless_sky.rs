use cantrip_api::*;
use cantrip_mechanics::{library, lands_you_control, select, tokens, triggers};
use cantrip_oracle as oracle;

/// "Search your library for up to three land cards, reveal them, put them into your hand, then shuffle" (CR 701.23, 701.20): any
/// land, not only a basic one. The library is shuffled even when nothing is found (CR 701.24).
fn search_up_to_three_lands(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_hand(g, item.controller, item.object, select::land_cards(select::up_to(3)), true).map(|_| ())
}

/// "Create an X/X green Spirit creature token, where X is the number of lands you control" (CR 111.1, 608.2h): the lands its
/// controller controls as the ability resolves. With no land the token is 0/0 and goes to the graveyard (CR 704.5f).
fn create_a_spirit_of_your_lands(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let lands = lands_you_control(g, item.controller) as i32;
    tokens::create_sized(g, item.object, item.controller, &SPIRIT_X_X_GREEN, (lands, lands), 1)?;
    Ok(())
}

/// An X/X green Spirit creature token (CR 111.4): the generic definition, 0/0, its size given as it is made.
pub static SPIRIT_X_X_GREEN: CardDef = CardDef {
    has_cost: false,
    colors: Some(ColorSet::of(Color::Green)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(0),
    toughness: Some(0),
    ..token!(Spirit)
};

static MODAL: ModalDef = modes(&[
    mode(
        search_up_to_three_lands,
        "Search your library for up to three land cards, reveal them, put them into your hand, then shuffle.",
    ),
    mode(
        create_a_spirit_of_your_lands,
        "Create an X/X green Spirit creature token, where X is the number of lands you control.",
    ),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        triggers::THIS_DIES,
        &MODAL,
        "When Kura dies, choose one \u{2014}\n\u{2022} Search your library for up to three land cards, reveal them, put them into your hand, then shuffle.\n\u{2022} Create an X/X green Spirit creature token, where X is the number of lands you control.",
    )],
    ..oracle::KURA_THE_BOUNDLESS_SKY
};

pub static EXTRA: &[&CardDef] = &[&SPIRIT_X_X_GREEN];
