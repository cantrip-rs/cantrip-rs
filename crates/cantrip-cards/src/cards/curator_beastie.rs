use cantrip_api::*;
use cantrip_mechanics::{manifest_dread, triggers};
use cantrip_oracle as oracle;

/// "Colorless creatures you control enter with two additional +1/+1 counters on them" (CR 614.1c, 614.12, 105.2c): a creature as it
/// would exist on the battlefield under this creature's controller, a face-down one included (CR 708.2a, 708.3); this creature is
/// not yet there for what enters with it.
fn colorless_creature_you_control_enters(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::ZoneChange(z)
        if z.to.is(ZoneKind::Battlefield)
            && z.controller == asker.controller
            && q.chars(z.object).is(CardType::Creature)
            && q.chars(z.object).colors.is_empty())
}

fn two_additional_plus_one_counters(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::ZoneChange(z) = proposal {
        z.counters[CounterKind::PlusOne as usize] += 2;
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS_OR_ATTACKS, manifest_dread::controller_manifests_dread, "Whenever this creature enters or attacks, manifest dread.")],
    replacements: &[replacement(
        ReplacementKind::ZoneChange,
        colorless_creature_you_control_enters,
        two_additional_plus_one_counters,
        "enters with two additional +1/+1 counters",
    )],
    ..oracle::CURATOR_BEASTIE
};
