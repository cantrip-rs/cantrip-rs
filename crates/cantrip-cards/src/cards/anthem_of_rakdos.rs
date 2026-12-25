use cantrip_api::*;
use cantrip_mechanics::triggers::CREATURE_YOU_CONTROL_ATTACKS;
use cantrip_mechanics::{pump, replacements, targets, you_have_no_cards_in_hand};
use cantrip_oracle as oracle;

/// "Whenever a creature you control attacks, it gets +2/+0 until end of turn and this enchantment deals 1 damage to you" (CR 603.2c,
/// 611.2c): the attacker is the trigger's subject, and the 1 damage is from this enchantment to its controller, which hellbent's
/// doubling then applies to. The pump is nothing if the attacker has left the battlefield; the damage is not.
fn attacker_gets_plus_two_and_this_deals_one_damage_to_you(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(attacker) = item.subject else { return Ok(()) };
    if targets::permanent(g, attacker) {
        pump(g, item.object, attacker, 2, 0);
    }
    g.damage(item.object, Target::Player(item.controller), 1);
    Ok(())
}

/// "If a source you control would deal damage to a permanent or player, it deals double that damage instead" (CR 614.1a, 120.3),
/// as long as you have no cards in hand (hellbent): read as the damage is dealt, so a source you control includes this
/// enchantment's own 1 damage.
fn source_you_control_would_deal_damage_with_no_cards_in_hand(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Damage(d) if d.amount > 0 && q.controller(d.source) == asker.controller) && you_have_no_cards_in_hand(q, asker)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        CREATURE_YOU_CONTROL_ATTACKS,
        attacker_gets_plus_two_and_this_deals_one_damage_to_you,
        "Whenever a creature you control attacks, it gets +2/+0 until end of turn and this enchantment deals 1 damage to you.",
    )],
    replacements: &[replacement(
        ReplacementKind::Damage,
        source_you_control_would_deal_damage_with_no_cards_in_hand,
        replacements::double_that_damage,
        "Hellbent \u{2014} As long as you have no cards in hand, if a source you control would deal damage to a permanent or player, it deals double that damage to that permanent or player instead.",
    )],
    ..oracle::ANTHEM_OF_RAKDOS
};
