use cantrip_api::*;
use cantrip_mechanics::{cloak, effects, face_down, triggers};
use cantrip_oracle as oracle;

const CLOAK_TOP_CARD: Question =
    Question::new("CloakTopCard", "cloak the top card of your library?", "Chosen as the ability resolves", "Cloak it", "Don't");

fn flying_counter_on_each_face_down_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> =
        g.permanents_of(item.controller).into_iter().filter(|&id| g.obj(id).face_down && g.chars(id).is(CardType::Creature)).collect();
    effects::counters_on_each(g, &creatures, CounterKind::Flying, 1);
    Ok(())
}

/// "Face-down creatures you control enter with a flying counter on them" (CR 614.1c, 614.12, 708.3): a creature that is face down as it
/// is about to enter under your control, whatever puts it there.
fn face_down_creature_enters_under_your_control(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::ZoneChange(z)
        if z.to.is(ZoneKind::Battlefield) && z.controller == asker.controller && face_down::creature_entering(q, z.object))
}

fn with_a_flying_counter(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::ZoneChange(z) = proposal {
        z.counters[CounterKind::Flying as usize] += 1;
    }
}

fn may_cloak_top_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&CLOAK_TOP_CARD))? {
        cloak::cloak_top_of_library(g, item.controller, item.controller)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::ZoneChange,
        face_down_creature_enters_under_your_control,
        with_a_flying_counter,
        "enters with a flying counter",
    )],
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            flying_counter_on_each_face_down_creature,
            "When this enchantment enters, put a flying counter on each face-down creature you control.",
        ),
        triggered(triggers::YOUR_UPKEEP, may_cloak_top_card, "At the beginning of your upkeep, you may cloak the top card of your library."),
    ],
    ..oracle::VEILED_ASCENSION
};
