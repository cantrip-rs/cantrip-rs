use cantrip_api::*;
use cantrip_mechanics::targets::filters;
use cantrip_oracle as oracle;

/// The attack cost applies only to this creature (CR 508.1h). It is paid as attackers are declared.
fn this_attacks(_: &dyn Query, asker: &Asker, attacker: ObjectId, _: Target) -> bool {
    attacker == asker.source
}

pub static CARD: CardDef = CardDef {
    attack_cost_rules: &[AttackPayment { applies: this_attacks, cost: sacrifice(1, filters::land), grouped: false, one: "a land", many: "lands" }],
    ..oracle::EXALTED_DRAGON
};
