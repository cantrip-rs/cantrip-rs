use cantrip_api::*;
use cantrip_mechanics::{library, partner_with, permanents_with_subtype_you_control, select};
use cantrip_oracle as oracle;

fn chosen(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    partner_with::named(q, choice, "Nissa's Chosen")
}

/// "A card named Nissa's Chosen" (CR 201.2a, 701.23b): it may be left unfound.
const NISSAS_CHOSEN: Selection = Selection::of(select::up_to(1), &[cantrip_api::select::part(&(chosen as SelectFn), 0, "")]).called("card named Nissa's Chosen");

/// "+1: Search your library for a card named Nissa's Chosen, put it onto the battlefield, then shuffle." (CR 701.23a)
fn find_nissas_chosen(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_battlefield(g, item.controller, item.object, NISSAS_CHOSEN, false)?;
    Ok(())
}

/// "+1: You gain 2 life for each Elf you control." (CR 109.2): each Elf permanent, counted as this resolves, and one gain of it all.
fn life_for_elves(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let elf = g.words(item.object).subtype(Subtype::Elf);
    let elves = permanents_with_subtype_you_control(g, item.controller, elf);
    g.gain_life(item.controller, 2 * elves as i32);
    Ok(())
}

/// "−7: Search your library for any number of Elf creature cards, put them onto the battlefield, then shuffle." (CR 701.23a): they
/// enter together.
fn find_elves(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    const ELVES: Selection = Selection::of(select::ANY_NUMBER, &[select::CREATURE, select::subtype_card(Subtype::Elf)]).called("Elf creature");
    library::find_to_battlefield(g, item.controller, item.object, ELVES, false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), find_nissas_chosen, "+1: Search your library for a card named Nissa's Chosen, put it onto the battlefield, then shuffle."),
        ability(loyalty(1), life_for_elves, "+1: You gain 2 life for each Elf you control."),
        ability(loyalty(-7), find_elves, "\u{2212}7: Search your library for any number of Elf creature cards, put them onto the battlefield, then shuffle."),
    ],
    ..oracle::NISSA_REVANE
};
