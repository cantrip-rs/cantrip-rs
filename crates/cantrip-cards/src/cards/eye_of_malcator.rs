use cantrip_api::*;
use cantrip_mechanics::effects::{self, CreatureForm, becomes_creature_in_addition};
use cantrip_mechanics::triggers::{self, THIS_ENTERS};
use cantrip_oracle as oracle;

/// "This artifact becomes a 4/4 Phyrexian Eye artifact creature until end of turn" (CR 613.1d, 611.2a): the artifact keeps its
/// types, so it is still an artifact, and the creature form ends with the turn.
fn becomes_4_4_eye_until_end_of_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    becomes_creature_in_addition(g, item, &CreatureForm::new(4, 4, &[Subtype::Phyrexian, Subtype::Eye]), Duration::EndOfTurn)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::scry_two, "When this artifact enters, scry 2. (Look at the top two cards of your library, then put any number of them on the bottom and the rest on top in any order.)"),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::another_artifact_you_control_enters),
            becomes_4_4_eye_until_end_of_turn,
            "Whenever another artifact you control enters, this artifact becomes a 4/4 Phyrexian Eye artifact creature until end of turn.",
        ),
    ],
    ..oracle::EYE_OF_MALCATOR
};
