use cantrip_api::*;
use cantrip_mechanics::{effects, statics, station, triggers};
use cantrip_oracle as oracle;

const THREE_PLUS: &str = "3+ | Whenever you cast an artifact spell, draw a card. Put a charge counter on this Spacecraft.";
const TWELVE_PLUS: &str = "12+ | Flying";

/// The 12+ striation's layer 6 part (CR 722.2b, 613.1f): it has flying and the static ability "This Spacecraft gets +1/+0 for each
/// artifact you control". What takes its abilities later in layer 6 takes both (CR 613.7), and the +1/+0 with them.
fn flying_and_the_bonus(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    statics::have_flying(q, source, chars);
    station::has::<1>(q, source, chars);
}

pub static CARD: CardDef = CardDef {
    abilities: &[station::ability(
        "Station (Tap another creature you control: Put charge counters equal to its power on this Spacecraft. Station only as a sorcery. It's an artifact creature at 12+.)",
    )],
    // The 3+ striation (CR 722.2a): while it has three or more charge counters it has the triggered ability in its `delayed` list.
    statics: &[
        static_ability(Layer::Ability, station::charged::<3>, station::has::<0>, THREE_PLUS),
        // The 12+ striation (CR 722.2b): a 0/8 artifact creature with flying that gets +1/+0 for each artifact its controller controls.
        static_ability(Layer::Type, station::charged::<12>, station::is_a_creature, TWELVE_PLUS),
        static_ability(Layer::Ability, station::charged::<12>, flying_and_the_bonus, TWELVE_PLUS).continues(),
        static_ability(Layer::PtSet, station::charged::<12>, statics::base_pt::<0, 8>, TWELVE_PLUS).continues(),
    ],
    delayed: &[
        triggered(
            triggers::ARTIFACT_SPELL_YOU_CAST,
            effects::draw_a_card_then_put_a_counter_on_this::<{ CounterKind::Charge as usize }>,
            "Whenever you cast an artifact spell, draw a card. Put a charge counter on this Spacecraft.",
        ),
        // The 12+ striation's static ability (CR 722.2b), which the Craft has while it has twelve or more charge counters.
        granted_static_ability(
            Layer::PtModify,
            statics::itself,
            statics::plus_per_artifact_you_control::<1, 0>,
            "This Spacecraft gets +1/+0 for each artifact you control.",
        ),
    ],
    ..oracle::UTHROS_RESEARCH_CRAFT
};
