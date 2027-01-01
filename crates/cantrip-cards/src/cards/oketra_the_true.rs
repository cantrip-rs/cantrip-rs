use cantrip_api::*;
use cantrip_mechanics::{creatures_you_control_except, tokens};
use cantrip_oracle as oracle;

/// "Oketra can't attack or block unless you control at least three other creatures" (CR 508.1c, 509.1b): asked as attackers and
/// blockers are declared, and never again once Oketra is in combat (the ruling).
fn attack_rule(q: &dyn Query, asker: &Asker, attacker: ObjectId, _defender: Target) -> bool {
    attacker != asker.source || creatures_you_control_except(q, asker.controller, asker.source) >= 3
}

fn block_rule(q: &dyn Query, source: ObjectId, blocker: ObjectId, _attacker: ObjectId) -> bool {
    blocker != source || creatures_you_control_except(q, q.controller(source), source) >= 3
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{3}{W}"), tokens::create_a_vigilant_warrior, "{3}{W}: Create a 1/1 white Warrior creature token with vigilance.")],
    attack_rules: &[attack_rule],
    block_rules: &[block_rule],
    ..oracle::OKETRA_THE_TRUE
};

pub static EXTRA: &[&CardDef] = &[&tokens::WARRIOR_1_1_WHITE];
