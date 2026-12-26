use cantrip_api::*;
use cantrip_mechanics::{choose, morph};
use cantrip_oracle as oracle;

/// The size chosen, "5/1 or 1/5", by the index of its label.
const SIZES: [(i32, i32); 2] = [(5, 1), (1, 5)];

/// "As this creature enters ..., it becomes your choice of 5/1 or 1/5" (CR 614.1c): the size is part of its copiable values (CR 707.2), set
/// on whatever it is so far, so a permanent that enters as a copy of it has its own controller choose.
fn sized_as_it_enters(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    choose::option_as_enters(g, entering, &CARD, 0..2)?;
    let (power, toughness) = SIZES[usize::from(entering.chosen_option.is_some_and(|chosen| chosen.index == 1))];
    let q: &dyn Query = g;
    let values = entering.copy.unwrap_or_else(|| q.copiable_values(entering.object));
    entering.copy = Some(values.sized(power, toughness));
    Ok(())
}

/// "As this creature ... is turned face up, it becomes your choice of 5/1 or 1/5" (CR 708.11): chosen while it turns up, before anything can
/// see it face up as neither, and again part of its copiable values.
fn sized_as_it_turns_up(g: &mut dyn Game, asker: &Asker) {
    let card = g.card_id(&CARD);
    let Ok(chosen) = choose::option(g, asker.controller, asker.source, card, 0..2) else { return };
    let (power, toughness) = SIZES[usize::from(chosen)];
    let values = g.copiable_values(asker.source).sized(power, toughness);
    g.set_copy(asker.source, values);
}

pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{2}{U}")), "Morph {2}{U}")],
    enters_as_copy: Some(sized_as_it_enters),
    as_turned_face_up: Some(sized_as_it_turns_up),
    labels: &["5/1", "1/5"],
    ..oracle::AQUAMORPH_ENTITY
};
