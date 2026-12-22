use cantrip_api::*;
use cantrip_mechanics::{station, statics, tokens, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

const SEVEN_PLUS: &str = "7+ | Flying";

/// The 7+ striation's layer 6 part: flying and the static ability "Artifact creatures you control get +1/+1", together, so that
/// both continue the one effect that began in layer 4 (CR 613.6, 722.2a-b) and the Cube has them under an earlier "loses all
/// abilities"; a later one takes them both (CR 613.7).
fn flying_and_the_pump_grant(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    statics::have_flying(q, source, chars);
    station::has::<0>(q, source, chars);
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "When this Spacecraft enters, create two 1/1 colorless Borg artifact creature tokens" (CR 603.6a, 111.1, 111.2): both
        // tokens are created at once, as one event, under the ability's controller. The shared body.
        triggered(THIS_ENTERS, tokens::create_borg::<2>, "When this Spacecraft enters, create two 1/1 colorless Borg artifact creature tokens."),
        station::ability("Station (Tap another creature you control: Put charge counters equal to its power on this Spacecraft. Station only as a sorcery. It's an artifact creature at 7+.)"),
    ],
    statics: &[
        // "{7+}[abilities][P/T]" (CR 722.2a-b): while it has seven or more charge counters it is an artifact creature with base
        // power and toughness 4/4 in addition to its other types, and has the striation's abilities.
        static_ability(Layer::Type, station::charged::<7>, station::is_a_creature, SEVEN_PLUS),
        static_ability(Layer::Ability, station::charged::<7>, flying_and_the_pump_grant, SEVEN_PLUS).continues(),
        static_ability(Layer::PtSet, station::charged::<7>, statics::base_pt::<4, 4>, SEVEN_PLUS).continues(),
    ],
    // The 7+ striation's static ability (CR 722.2a), which the Cube has while it has seven or more charge counters. It pumps the
    // Cube itself, which the same striation makes an artifact creature (CR 613.1f, 613.4c).
    delayed: &[granted_static_ability(
        Layer::PtModify,
        statics::your_artifact_creatures,
        statics::plus_pt::<1, 1>,
        "Artifact creatures you control get +1/+1.",
    )],
    ..oracle::CLASS_4_TACTICAL_CUBE
};

pub static EXTRA: &[&CardDef] = &[&tokens::BORG];
