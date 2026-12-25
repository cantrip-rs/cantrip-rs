use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Creatures with power 2 or less can't attack you." (CR 508.1c): a creature whose power is 2 or less, whoever controls it, may
/// not attack Reverence's controller. Attacks on that player's planeswalkers and battles are not affected.
fn power_two_or_less_cant_attack_you(q: &dyn Query, asker: &Asker, attacker: ObjectId, at: Target) -> bool {
    at != Target::Player(asker.controller) || q.chars(attacker).power.is_some_and(|power| power > 2)
}

pub static CARD: CardDef = CardDef { attack_rules: &[power_two_or_less_cant_attack_you], ..oracle::REVERENCE };
