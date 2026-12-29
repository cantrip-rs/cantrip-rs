use cantrip_api::*;
use cantrip_mechanics::{effects, replacements, statics, triggers};
use cantrip_oracle as oracle;

/// "If a source would deal damage to a creature you control" (CR 614.1a, 120.3): any source, whoever controls it.
fn damage_to_a_creature_you_control(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Damage(d) if matches!(d.target, Target::Object(id) if statics::creature_you_control(q, asker, id)))
}


pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, |g, item| effects::draw(g, item, 1), "When this enchantment enters, draw a card.")],
    replacements: &[replacement(ReplacementKind::Damage, damage_to_a_creature_you_control, replacements::minus::<1>, "deals that much damage minus 1 instead")],
    ..oracle::LASHKNIFE_BARRIER
};
