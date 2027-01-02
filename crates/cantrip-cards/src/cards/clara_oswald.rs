use cantrip_api::*;
use cantrip_mechanics::commander;
use cantrip_oracle as oracle;

/// "If a triggered ability of a Doctor you control triggers, that ability triggers an additional time." (CR 603.2d): the ability's
/// source a permanent under Clara's controller with the Doctor subtype as it is when the ability triggers (as it last existed for
/// one that looks back); Doctor is a word of her text (CR 612.2).
fn a_doctor_you_control(q: &dyn Query, asker: &Asker, _: &Event, triggering: &Triggering) -> bool {
    triggering.of_a_permanent_controlled_by(asker.controller) && q.chars(triggering.source).has_subtype(q.words(asker.source).subtype(Subtype::Doctor))
}

pub static CARD: CardDef = CardDef {
    chooses_commander_color: true,
    statics: &[characteristic_defining(
        Layer::Color,
        commander::the_color_chosen_before_the_game,
        "Impossible Girl — If Clara Oswald is your commander, choose a color before the game begins. Clara Oswald is the chosen color.",
    )],
    additional_triggers: &[a_doctor_you_control],
    ..oracle::CLARA_OSWALD
};
