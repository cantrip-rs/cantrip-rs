use cantrip_api::*;
use cantrip_mechanics::{replacements, statics, targets};
use cantrip_oracle as oracle;

/// "The next time damage would be dealt to target creature this turn, destroy that creature instead" (CR 611.2a, 614.1a): a replacement
/// effect about that creature, used up by the damage dealt to it at one time.
fn damage_to_that_creature(_: &dyn Query, _: &Asker, creature: ObjectId, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Damage(d) if d.target == Target::Object(creature))
}

fn is_not_dealt(q: &dyn Query, asker: &Asker, _: ObjectId, proposal: &mut Proposal) {
    replacements::damage_is_not_dealt(q, asker, proposal);
}

fn destroy_that_creature(_: &mut dyn Game, _: &Asker, creature: ObjectId, _: &[Replaced]) -> Vec<Together> {
    vec![Together::Destroy { permanent: creature, by_rules: false }]
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, statics::itself, statics::attacks_each_combat_if_able, "This creature attacks each combat if able.")],
    abilities: &[ability(
        cost("{B}").and(SACRIFICE_THIS),
        replacements::make_replacement_about_target_this_turn,
        "{B}, Sacrifice this creature: The next time damage would be dealt to target creature this turn, destroy that creature instead.",
    )
    .targets(&[targets::CREATURE])],
    granted_replacements: &[granted_replacement(ReplacementKind::Damage, damage_to_that_creature, is_not_dealt, "destroys that creature instead")
        .once()
        .then(destroy_that_creature)
        .text("The next time damage would be dealt to target creature this turn, destroy that creature instead.")],
    ..oracle::KILL_SUIT_CULTIST
};
