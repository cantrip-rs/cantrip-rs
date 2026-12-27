use cantrip_api::*;
use cantrip_mechanics::attach::equip;
use cantrip_mechanics::replacements;
use cantrip_oracle as oracle;

/// "If equipped creature would deal combat damage" (CR 614.1a, 510.2): to anything; zero damage is none to double (CR 120.8).
fn equipped_creature_would_deal_combat_damage(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Damage(d) if d.combat && d.amount > 0 && q.attached_to(asker.source) == Some(d.source))
}

/// "If another creature would deal combat damage to equipped creature" (CR 614.1a, 510.2).
fn another_creature_would_deal_combat_damage_to_equipped_creature(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Damage(d) if d.combat && d.amount > 0
        && q.attached_to(asker.source).is_some_and(|host| d.source != host && d.target == Target::Object(host)))
}

pub static CARD: CardDef = CardDef {
    replacements: &[
        replacement(
            ReplacementKind::Damage,
            equipped_creature_would_deal_combat_damage,
            replacements::double_that_damage,
            "If equipped creature would deal combat damage, it deals double that damage instead.",
        ),
        replacement(
            ReplacementKind::Damage,
            another_creature_would_deal_combat_damage_to_equipped_creature,
            replacements::double_that_damage,
            "If another creature would deal combat damage to equipped creature, it deals double that damage to equipped creature instead.",
        ),
    ],
    abilities: &[equip(mana("{2}"), "Equip {2}")],
    ..oracle::INQUISITORS_FLAIL
};
