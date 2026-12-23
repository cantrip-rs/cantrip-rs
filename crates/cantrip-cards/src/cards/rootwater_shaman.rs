use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "You may cast Aura spells with enchant creature as though they had flash" (CR 601.3b, 303.4a): its controller's Auras whose
/// enchant ability names a creature. The enchant ability's spec is read from the spell's own characteristics (`CardDef::enchant`),
/// and its filter is compared with the creature target filter (`std::ptr::fn_addr_eq`), so an Aura enchanting a land or any other
/// permanent is not covered.
fn creature_aura_you_cast(q: &dyn Query, asker: &Asker, spell: ObjectId, caster: PlayerId) -> bool {
    let chars = q.chars(spell);
    let enchants_a_creature = chars.abilities.iter().flatten().any(|a| {
        a.index == AbilityRef::ENCHANT
            && q.card(a.card).enchant.is_some_and(|spec| std::ptr::fn_addr_eq(spec.filter, targets::creature_filter as TargetFilter))
    });
    caster == asker.controller && chars.has_subtype(Subtype::Aura) && enchants_a_creature
}

pub static CARD: CardDef = CardDef {
    flash_rules: &[creature_aura_you_cast],
    ..oracle::ROOTWATER_SHAMAN
};
