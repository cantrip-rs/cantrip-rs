use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Gain control of up to three target creatures" (CR 611.2a, 613.1b): no duration is named, so it lasts as long as each creature
/// is on the battlefield. Every target still legal comes over together (CR 608.2b).
fn gain_control_of_the_targets(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = targets::legal_objects(g, item);
    g.gain_control_of_all(item.object, &creatures, item.controller, Duration::Indefinite);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), effects::draw_a_card, "+1: Draw a card."),
        ability(loyalty(1), effects::untap_all_creatures_you_control, "+1: Untap all creatures you control."),
        ability(loyalty(-9), gain_control_of_the_targets, "\u{2212}9: Gain control of up to three target creatures.").targets(&[targets::CREATURE.between(0, 3)]),
    ],
    ..oracle::JACE_INGENIOUS_MIND_MAGE
};
