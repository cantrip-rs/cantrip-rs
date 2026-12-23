use cantrip_api::*;
use cantrip_mechanics::triggers::BEGINNING_OF_YOUR_COMBAT;
use cantrip_mechanics::{delayed, history, library, tokens};
use cantrip_oracle as oracle;

/// The 2/1 red Elemental creature token with trample and haste (CR 111.1, 111.4). Lagomos, Hand of Hatred makes it.
static ELEMENTAL_2_1_RED_TRAMPLE_HASTE: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Red)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(1),
    keywords: Keywords::of(&[Keyword::Haste, Keyword::Trample]),
    text: "Trample, haste",
    ..token!(Elemental)
};

/// "At the beginning of combat on your turn, create a 2/1 red Elemental creature token with trample and haste. Sacrifice it at
/// the beginning of the next end step." (CR 111.1, 603.7c): the token enters with trample and haste, and a delayed ability about
/// exactly that token sacrifices it at the beginning of the next end step, which is this turn's.
fn elemental_that_is_sacrificed(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let made = tokens::create(g, item.controller, &ELEMENTAL_2_1_RED_TRAMPLE_HASTE, 1)?;
    delayed::at_next_end_step_about(g, item, 0, &made);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            BEGINNING_OF_YOUR_COMBAT,
            elemental_that_is_sacrificed,
            "At the beginning of combat on your turn, create a 2/1 red Elemental creature token with trample and haste. Sacrifice it at the beginning of the next end step.",
        ),
        ability(
            TAP,
            library::search_for_a_card_to_hand,
            "{T}: Search your library for a card, put it into your hand, then shuffle. Activate only if five or more creatures died this turn.",
        )
        .condition(history::n_or_more_creatures_died_this_turn::<5>),
    ],
    delayed: &[delayed_trigger(delayed::sacrifice_created, "Sacrifice it at the beginning of the next end step.")],
    ..oracle::LAGOMOS_HAND_OF_HATRED
};

pub static EXTRA: &[&CardDef] = &[&ELEMENTAL_2_1_RED_TRAMPLE_HASTE];
