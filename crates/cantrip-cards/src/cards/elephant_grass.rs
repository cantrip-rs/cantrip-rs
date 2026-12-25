use cantrip_api::*;
use cantrip_mechanics::{cumulative_upkeep, cumulative_upkeep::Payment, statics};
use cantrip_oracle as oracle;

/// The creature is black, as this enchantment's text says it (CR 612.2).
fn is_black(q: &dyn Query, asker: &Asker, creature: ObjectId) -> bool {
    q.chars(creature).colors.has(q.words(asker.source).color(Color::Black))
}

/// "Black creatures can't attack you" (CR 508.1c): a planeswalker or a battle may still be attacked.
fn black_creatures_cant_attack_you(q: &dyn Query, asker: &Asker, attacker: ObjectId, target: Target) -> bool {
    target != Target::Player(asker.controller) || !is_black(q, asker, attacker)
}

/// "Nonblack creatures can't attack you unless their controller pays {2} for each creature they control that's attacking you"
/// (CR 508.1d, 508.1h).
fn nonblack_creatures_attacking_you_cost_2(q: &dyn Query, asker: &Asker, attacker: ObjectId, target: Target) -> Option<ManaCost> {
    if is_black(q, asker, attacker) { None } else { statics::attacking_you_costs::<2>(q, asker, attacker, target) }
}

pub static CARD: CardDef = CardDef {
    abilities: &[cumulative_upkeep!(
            Payment::Mana(mana("{1}")),
            "Cumulative upkeep {1} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)"
        )],
    attack_rules: &[black_creatures_cant_attack_you],
    attack_costs: &[nonblack_creatures_attacking_you_cost_2],
    ..oracle::ELEPHANT_GRASS
};
