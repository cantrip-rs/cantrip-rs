use cantrip_api::*;
use cantrip_mechanics::{effects, library, select};
use cantrip_oracle as oracle;

/// "A basic Forest or Plains card" (CR 205.4a, 305.6): a card with the basic supertype and the Forest or the Plains land type, as
/// it is in the library. Forest and Plains are read through Flower's words (CR 612).
fn basic_forest_or_plains(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    let words = q.words(choice.source);
    let (forest, plains) = (words.subtype(Subtype::Forest), words.subtype(Subtype::Plains));
    Verdict::each(choice, |card| select::is_basic_of_type(q, card, forest) || select::is_basic_of_type(q, card, plains))
}

/// "Search your library for a basic Forest or Plains card, reveal it, put it into your hand, then shuffle." (CR 701.23, 205.4a):
/// up to one such card is found, so the search may find nothing even when the library holds one; the library is shuffled either way.
fn flower(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = select::Selection::new(select::up_to(1))
        .with(select::part(&(basic_forest_or_plains as SelectFn), 0, ""))
        .called("basic Forest or Plains card");
    library::find_to_hand(g, item.controller, item.object, rule, true)?;
    Ok(())
}

/// Flower: the search of `flower`, cast for {G/W} (hybrid: green or white pays).
pub static FLOWER: CardDef = CardDef {
    spell: spell(&[], flower),
    ..oracle::FLOWER
};

/// "Creatures you control get +2/+2 until end of turn." (CR 611.2, 611.2c): the creatures the caster controls as it resolves,
/// and no creature that enters later.
pub static FLOURISH: CardDef = CardDef {
    spell: spell(&[], effects::creatures_you_control_get::<2, 2>),
    ..oracle::FLOURISH
};

pub static CARD: CardDef = CardDef { split: Some((&FLOWER, &FLOURISH)), ..oracle::FLOWER_FLOURISH };

pub static EXTRA: &[&CardDef] = &[&FLOWER, &FLOURISH];
