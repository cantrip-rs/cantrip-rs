use cantrip_api::*;
use cantrip_mechanics::chosen_type::{add_chosen_type, enters_choosing_a_creature_type};
use cantrip_mechanics::effects::may_draw;
use cantrip_mechanics::statics::{itself, shares_creature_type};
use cantrip_mechanics::{discard_chosen, triggers};
use cantrip_oracle as oracle;

static DRAW_FOR_EACH_SHARING: Question = Question::new(
    "Draw",
    "draw a card for each other creature you control that shares a creature type with it?",
    "If you do, discard a card",
    "Draw",
    "Don't draw",
);

/// "You may draw a card for each other creature you control that shares a creature type with it. If you do, discard a card."
/// (CR 121.2, 205.3m, 608.2c): the number is counted as the trigger resolves, each other creature you control counted once
/// however many creature types it shares with this creature (CR 205.3m), and the choice is all or nothing. With none there is
/// no card to draw, so nothing is asked; "if you do" is whether the player chose to draw, then the discard follows.
fn draw_for_each_other_creature_sharing_a_type(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mine = g.chars(item.object).subtypes;
    let count = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| id != item.object && g.chars(id).is(CardType::Creature) && shares_creature_type(mine, g.chars(id).subtypes))
        .count();
    if count > 0 && may_draw(g, item.controller, item.object, count as u32, &DRAW_FOR_EACH_SHARING)? {
        g.end_sentence();
        discard_chosen(g, item.controller, item.object, 1)?;
    }
    Ok(())
}

/// "As this creature enters, choose a creature type." (CR 614.12a) "This creature is the chosen type in addition to its other
/// types." (CR 205.1b, 613.1d): the choice and the added type are the shared helpers that Metallic Mimic uses too.
pub static CARD: CardDef = CardDef {
    enters: Some(enters_choosing_a_creature_type),
    statics: &[static_ability(Layer::Type, itself, add_chosen_type, "This creature is the chosen type in addition to its other types.")],
    abilities: &[
        triggered(
            triggers::THIS_ENTERS_OR_ATTACKS,
            draw_for_each_other_creature_sharing_a_type,
            "Whenever this creature enters or attacks, you may draw a card for each other creature you control that shares a creature type with it. If you do, discard a card.",
        ),
    ],
    ..oracle::TITAN_OF_LITTJARA
};
