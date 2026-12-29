use cantrip_api::*;
use cantrip_mechanics::replacements::owners_hand_instead_apply;
use cantrip_mechanics::{statics, targets};
use cantrip_oracle as oracle;

/// "If a creature you control that's enchanted would die" (CR 614.1a, 700.4): enchanted by any Aura, whoever controls it, as it would die.
fn your_enchanted_creature_would_die(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::ZoneChange(z) if z.from.is(ZoneKind::Battlefield)
        && z.to.is(ZoneKind::Graveyard)
        && q.controller(z.object) == asker.controller
        && q.chars(z.object).is(CardType::Creature)
        && targets::is_enchanted(q, z.object))
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[static_ability(
        Layer::PtModify,
        statics::enchanted_creatures_you_control,
        statics::plus_pt::<1, 1>,
        "Creatures you control that are enchanted get +1/+1.",
    )],
    replacements: &[replacement(
        ReplacementKind::ZoneChange,
        your_enchanted_creature_would_die,
        owners_hand_instead_apply,
        "returns it to its owner's hand instead of letting it die",
    )],
    ..oracle::NECROMANCERS_MAGEMARK
};
