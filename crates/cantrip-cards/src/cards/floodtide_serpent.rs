use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// The attack cost applies only to this creature (CR 508.1h).
fn this_attacks(_: &dyn Query, asker: &Asker, attacker: ObjectId, _: Target) -> bool {
    attacker == asker.source
}

pub static CARD: CardDef = CardDef {
    attack_cost_rules: &[AttackPayment {
        applies: this_attacks,
        cost: Cost::return_to_hand(1, targets::filters::enchantment),
        grouped: false,
        one: "an enchantment",
        many: "enchantments",
    }],
    ..oracle::FLOODTIDE_SERPENT
};
