use cantrip_api::*;
use cantrip_mechanics::{effects, fight, targets, triggers};
use cantrip_oracle as oracle;

/// Blow Up's sacrifice is a cost (CR 601.2h), so the creature is gone when this resolves: its power is the one it last had on the
/// battlefield (CR 113.7a, 608.2h), counters included.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::noncreature_spell_you_cast_with_at_least_mana_spent::<4>),
            effects::plus_one_counter_on_this,
            "Whenever you cast a noncreature spell, if at least four mana was spent to cast it, put a +1/+1 counter on this creature.",
        ),
        ability(
            TAP.and(SACRIFICE_THIS),
            fight::this_deals_its_power_to_first_target,
            "Blow Up \u{2014} {T}, Sacrifice this creature: It deals damage equal to its power to target creature. Activate only as a sorcery.",
        )
        .targets(&[targets::CREATURE])
        .sorcery_speed(),
    ],
    ..oracle::BLAZING_BOMB
};
