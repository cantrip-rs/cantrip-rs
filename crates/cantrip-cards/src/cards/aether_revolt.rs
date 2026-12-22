use cantrip_api::*;
use cantrip_mechanics::{effects, history, replacements, targets, triggers};
use cantrip_oracle as oracle;

/// "Revolt — As long as a permanent left the battlefield under your control this turn, if a source you control would deal noncombat damage
/// to an opponent or a permanent an opponent controls, it deals that much damage plus 2 instead." (CR 207.2c, 614.1a, 120.3): the shared
/// replacement, on only while a permanent has left under your control this turn, whoever caused it and however it left.
fn revolt_noncombat_damage(q: &dyn Query, asker: &Asker, p: &Proposal) -> bool {
    history::permanent_left_battlefield_this_turn(q, asker.controller) && replacements::noncombat_damage_you_deal_to_an_opponent_or_their_permanent(q, asker, p)
}

/// The damage of the first ability is noncombat damage dealt by a source you control, so the replacement adds to it as well.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_GET_ENERGY,
        effects::damage_first_target_that_much,
        "Whenever you get one or more {E}, this enchantment deals that much damage to any target.",
    )
    .targets(&[targets::ANY])],
    replacements: &[replacement(ReplacementKind::Damage, revolt_noncombat_damage, replacements::plus::<2>, "deals that much damage plus 2 instead")],
    ..oracle::AETHER_REVOLT
};
