use cantrip_api::*;
use cantrip_mechanics::{effects, fight, lands, targets};
use cantrip_oracle as oracle;

/// "Target Dinosaur you control" (CR 115.1, 109.2): a permanent you control that is a Dinosaur, read through the words of this
/// card's text (CR 612.2).
const DINOSAUR_YOU_CONTROL: TargetSpec =
    target(targets::permanent_of_subtype_you_control::<{ lands::sub(Subtype::Dinosaur) }>).labelled("Dinosaur you control");

/// "−7: Dinosaurs you control get +4/+4 until end of turn." (CR 611.2c): those you control as it resolves.
fn dinosaurs_get_four_four(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::subtype_you_control_get(g, item, Subtype::Dinosaur, 4, 4);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(2), effects::two_plus_one_counters_on_target, "+2: Put two +1/+1 counters on up to one target Dinosaur you control.")
            .targets(&[DINOSAUR_YOU_CONTROL.optional()]),
        ability(
            loyalty(-3),
            fight::first_target_bites_second,
            "\u{2212}3: Target Dinosaur you control deals damage equal to its power to target creature you don't control.",
        )
        .targets(&[DINOSAUR_YOU_CONTROL, targets::CREATURE_YOU_DONT_CONTROL]),
        ability(loyalty(-7), dinosaurs_get_four_four, "\u{2212}7: Dinosaurs you control get +4/+4 until end of turn."),
    ],
    ..oracle::HUATLI_DINOSAUR_KNIGHT
};
