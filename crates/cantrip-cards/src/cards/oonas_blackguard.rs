use cantrip_api::*;
use cantrip_mechanics::{effects, replacements, triggers};
use cantrip_oracle as oracle;

/// "Each other Rogue creature you control enters with an additional +1/+1 counter on it" (CR 614.1c, 614.12, 122.6): another
/// permanent about to enter under this permanent's controller that would be a Rogue creature there. A Rogue entering together
/// with this sees no Blackguard yet (the ruling).
fn another_rogue_creature_enters_under_you(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    let rogue = q.words(asker.source).subtype(Subtype::Rogue);
    matches!(proposal, Proposal::ZoneChange(z)
        if z.to.is(ZoneKind::Battlefield)
            && z.object != asker.source
            && z.controller == asker.controller
            && q.chars(z.object).is(CardType::Creature)
            && q.chars(z.object).has_subtype(rogue))
}

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::ZoneChange,
        another_rogue_creature_enters_under_you,
        replacements::enters_with_an_additional_plus_one_counter,
        "enters with an additional +1/+1 counter",
    )],
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, triggers::creature_you_control_with_a_plus_one_counter_deals_combat_damage_to_player),
        effects::that_player_discards_a_card,
        "Whenever a creature you control with a +1/+1 counter on it deals combat damage to a player, that player discards a card.",
    )],
    ..oracle::OONAS_BLACKGUARD
};
