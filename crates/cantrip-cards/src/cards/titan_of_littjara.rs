use cantrip_api::*;
use cantrip_mechanics::chosen_type::{add_chosen_type, enters_choosing_a_creature_type};
use cantrip_mechanics::statics::{self, itself};
use cantrip_mechanics::{discard_chosen, effects, triggers};
use cantrip_oracle as oracle;

static DRAW_PER_KINDRED: Question = Question::new(
    "Draw",
    "draw a card for each other creature you control that shares a creature type with {source}?",
    "If you do, discard a card",
    "Draw",
    "Don't draw",
);

/// "You may draw a card for each other creature you control that shares a creature type with it. If you do, discard a card."
/// (CR 121.2, 121.3, 205.3m, 608.2h): counted as this resolves, by the types "it" has then or last had; the choice is one "may"
/// for the whole draw. With no such creature there is no card to draw, so nothing is asked and "if you do" is false (as Katara,
/// Waterbending Master's draw).
fn draw_per_kindred_then_discard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let types = g.chars(item.object).subtypes;
    let count = g
        .permanents_of(you)
        .into_iter()
        .filter(|&id| id != item.object && g.chars(id).is(CardType::Creature) && statics::shares_creature_type(types, g.chars(id).subtypes))
        .count() as u32;
    if count > 0 && effects::may_draw(g, you, item.object, count, &DRAW_PER_KINDRED)? {
        discard_chosen(g, you, item.object, 1)?;
    }
    Ok(())
}

/// "As this creature enters, choose a creature type. This creature is the chosen type in addition to its other types."
/// (CR 614.12a, 205.1b, 607.2d).
pub static CARD: CardDef = CardDef {
    enters: Some(enters_choosing_a_creature_type),
    statics: &[static_ability(Layer::Type, itself, add_chosen_type, "This creature is the chosen type in addition to its other types.")],
    abilities: &[triggered(
        triggers::THIS_ENTERS_OR_ATTACKS,
        draw_per_kindred_then_discard,
        "Whenever this creature enters or attacks, you may draw a card for each other creature you control that shares a creature type with it. If you do, discard a card.",
    )],
    ..oracle::TITAN_OF_LITTJARA
};
