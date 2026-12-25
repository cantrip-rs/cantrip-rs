use cantrip_api::*;
use cantrip_mechanics::triggers::BEGINNING_OF_YOUR_COMBAT;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target enchanted creature or enchantment creature you control" (CR 115.1): a creature you control that has an Aura attached to it
/// or is an enchantment.
fn enchanted_or_enchantment_creature_you_control(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::permanent(q, id) && q.controller(id) == asker.controller && {
        let c = q.chars(id);
        c.is(CardType::Creature) && (targets::is_enchanted(q, id) || c.is(CardType::Enchantment))
    })
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        BEGINNING_OF_YOUR_COMBAT,
        effects::target_creature_gets_and_gains_trample::<1, 1>,
        "At the beginning of combat on your turn, target enchanted creature or enchantment creature you control gets +1/+1 and gains trample until end of turn.",
    )
    .targets(&[target(enchanted_or_enchantment_creature_you_control)])],
    ..oracle::NYX_HERALD
};
