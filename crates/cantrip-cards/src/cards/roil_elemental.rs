use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

const GAIN: Question = Question::new(
    "GainControl",
    "gain control of that creature?",
    "For as long as you control this creature",
    "Gain control",
    "Don't gain control",
);

/// "You may gain control of target creature for as long as you control this creature." (CR 608.2d, 611.2b): nothing if you have lost
/// control of this creature before the ability resolves (the ruling).
fn sweep_away(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&GAIN))? {
        effects::gain_control_of_target_while_you_control_source(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::LANDFALL,
        sweep_away,
        "Landfall \u{2014} Whenever a land you control enters, you may gain control of target creature for as long as you control this creature.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::ROIL_ELEMENTAL
};
