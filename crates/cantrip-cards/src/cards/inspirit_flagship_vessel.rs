use cantrip_api::*;
use cantrip_mechanics::{choose, station, statics, targets, triggers};
use cantrip_oracle as oracle;

/// The 1+ striation (CR 722.2a): while it has a charge counter it has the beginning-of-combat trigger.
const ONE_PLUS: &str = "1+ | At the beginning of combat on your turn, put your choice of a +1/+1 counter or two charge counters on up to one other target artifact.";

/// The 8+ striation: flying, "Other artifacts you control have hexproof and indestructible", and a 5/5 artifact creature.
const EIGHT_PLUS: &str = "8+ | Flying";
const PROTECT: &str = "Other artifacts you control have hexproof and indestructible.";

const PLUS_ONE: u8 = 0;

/// "Put your choice of a +1/+1 counter or two charge counters on up to one other target artifact": chosen as the ability
/// resolves (CR 608.2d), and nothing is asked without a legal target.
fn counter_of_your_choice(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(artifact) = targets::object(g, item, 0) else { return Ok(()) };
    let card = g.card_id(&CARD);
    let labels = vec![Label::Card(card, 0), Label::Card(card, 1)];
    if choose::one_of(g, item.controller, item.object, labels)? == PLUS_ONE {
        g.add_counters(artifact, CounterKind::PlusOne, 1);
    } else {
        g.add_counters(artifact, CounterKind::Charge, 2);
    }
    Ok(())
}

/// "Other artifacts you control" (CR 613.1f): artifacts under this permanent's controller but the permanent itself.
fn other_artifacts_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    affected != source && statics::your_artifacts(q, source, affected, so_far)
}

/// "8+ | Flying / Other artifacts you control have hexproof and indestructible" (CR 722.2a): flying and the static ability,
/// gained in layer 6.
fn flying_and_the_protection(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    statics::have_flying(q, source, chars);
    station::has::<1>(q, source, chars);
}

pub static CARD: CardDef = CardDef {
    abilities: &[station::ability(
        "Station (Tap another creature you control: Put charge counters equal to its power on this Spacecraft. Station only as a sorcery. It's an artifact creature at 8+.)",
    )],
    statics: &[
        static_ability(Layer::Ability, station::charged::<1>, station::has::<0>, ONE_PLUS),
        static_ability(Layer::Type, station::charged::<8>, station::is_a_creature, EIGHT_PLUS),
        static_ability(Layer::Ability, station::charged::<8>, flying_and_the_protection, EIGHT_PLUS).continues(),
        static_ability(Layer::PtSet, station::charged::<8>, statics::base_pt::<5, 5>, EIGHT_PLUS).continues(),
    ],
    // The abilities the striations give (CR 722.2a).
    delayed: &[
        triggered(triggers::BEGINNING_OF_YOUR_COMBAT, counter_of_your_choice, ONE_PLUS)
            .targets(&[targets::OTHER_ARTIFACT.between(0, 1)]),
        granted_static_ability(Layer::Ability, other_artifacts_you_control, statics::have_hexproof_and_indestructible, PROTECT),
    ],
    labels: &["A +1/+1 counter", "Two charge counters"],
    ..oracle::INSPIRIT_FLAGSHIP_VESSEL
};
