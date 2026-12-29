use cantrip_api::select::{Choice, SelectFn, Verdict};
use cantrip_api::*;
use cantrip_mechanics::chosen_type::{creatures_you_control_of_chosen_type, enters_choosing_a_creature_type};
use cantrip_mechanics::statics::plus_pt;
use cantrip_mechanics::{lands, library, select};
use cantrip_oracle as oracle;

/// "A creature card of the chosen type" (CR 205.3m, 607.2d): `word` is the type chosen as the artifact entered, not a word of
/// its text, so no text change reads it; `u32::MAX` when none was chosen, and then no card is one.
fn of_the_chosen_type(q: &dyn Query, choice: &Choice, word: u32) -> Verdict {
    let chosen = u16::try_from(word).ok().map(lands::printed);
    Verdict::each(choice, |card| chosen.is_some_and(|t| q.chars(card).has_subtype(t)))
}

/// "Look at the top three cards of your library. You may reveal a creature card of the chosen type from among them and put it
/// into your hand. Put the rest on the bottom of your library in a random order." (CR 701.20a, 401.4).
fn look_at_three_for_the_chosen_type(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let chosen = g.state().chosen_subtype(g.linked(item)).map_or(u32::MAX, |t| u32::from(lands::sub(t)));
    let rule = select::creature_cards(select::up_to(1)).with(select::part(&(of_the_chosen_type as SelectFn), chosen, ""));
    library::look_at_top_select(g, item.controller, item.object, 3, rule, true, library::Rest::BottomRandom)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(enters_choosing_a_creature_type),
    abilities: &[ability(
        cost("{3}").and(TAP),
        look_at_three_for_the_chosen_type,
        "{3}, {T}: Look at the top three cards of your library. You may reveal a creature card of the chosen type from among them and put it into your hand. Put the rest on the bottom of your library in a random order.",
    )],
    statics: &[static_ability(Layer::PtModify, creatures_you_control_of_chosen_type, plus_pt::<1, 1>, "Creatures you control of the chosen type get +1/+1.")],
    ..oracle::ICON_OF_ANCESTRY
};
