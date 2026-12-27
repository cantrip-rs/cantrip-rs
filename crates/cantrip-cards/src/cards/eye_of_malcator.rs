use cantrip_api::*;
use cantrip_mechanics::triggers::{self, THIS_ENTERS};
use cantrip_mechanics::{Animation, animate, effects};
use cantrip_oracle as oracle;

/// "This artifact becomes a 4/4 Phyrexian Eye artifact creature until end of turn" (CR 613.1d, 611.2a): "artifact creature" keeps its
/// card types and other subtypes, and Phyrexian and Eye replace any creature types it had (CR 205.1b).
fn becomes_4_4_eye_until_end_of_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let words = g.words(item.object);
    let animation = Animation {
        power: 4,
        toughness: 4,
        colors: None,
        types: TypeSet::of(&[CardType::Artifact]),
        subtypes: &[words.subtype(Subtype::Phyrexian), words.subtype(Subtype::Eye)],
        all_creature_types: false,
        replaces_creature_types: true,
        keywords: Keywords::NONE,
        ability: None,
    };
    animate(g, item.object, item.object, &animation, Duration::EndOfTurn);
    Ok(())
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
