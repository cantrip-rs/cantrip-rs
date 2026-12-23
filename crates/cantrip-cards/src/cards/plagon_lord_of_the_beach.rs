use cantrip_api::*;
use cantrip_mechanics::{combat, effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Draw a card for each creature you control with toughness greater than its power" (CR 121.1, 608.2h): counted as this ability
/// resolves, Plagon itself among them (0/3 as it enters).
fn draw_a_card_for_each_creature_you_control_with_toughness_greater_than_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let asker = Asker::spell(item.object, item.controller);
    let count = g.permanents_of(item.controller).into_iter().filter(|&id| combat::your_creature_with_toughness_greater_than_power(g, &asker, id)).count();
    effects::draw(g, item, count as u32)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            draw_a_card_for_each_creature_you_control_with_toughness_greater_than_power,
            "When Plagon enters, draw a card for each creature you control with toughness greater than its power.",
        ),
        // "Target creature you control assigns combat damage equal to its toughness rather than its power this turn" (CR 510.1a,
        // 611.2a): the keyword is granted until end of turn, so the creature's damage is assigned by toughness in combat.
        ability(
            cost("{W/U}"),
            effects::first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::AssignsDamageByToughness]).0 }>,
            "{W/U}: Target creature you control assigns combat damage equal to its toughness rather than its power this turn.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL]),
    ],
    ..oracle::PLAGON_LORD_OF_THE_BEACH
};
