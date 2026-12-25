use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// Damage to the creature this Aura is attached to (CR 303.4b).
fn damage_to_enchanted_creature(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    let creature = q.state().obj(asker.source).attached_to;
    matches!(proposal, Proposal::Damage(d) if creature.is_some() && d.target.object() == creature)
}

/// "... is dealt to its controller instead" (CR 614.9): the enchanted creature's, not this Aura's.
fn dealt_to_its_controller_instead(q: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::Damage(d) = proposal
        && let Target::Object(creature) = d.target
    {
        d.target = Target::Player(q.controller(creature));
    }
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    replacements: &[replacement(ReplacementKind::Damage, damage_to_enchanted_creature, dealt_to_its_controller_instead,
        "All damage that would be dealt to enchanted creature is dealt to its controller instead.")],
    ..oracle::TREACHEROUS_LINK
};
