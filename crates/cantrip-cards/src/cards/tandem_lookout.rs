use cantrip_api::*;
use cantrip_mechanics::{effects, soulbond, statics, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // Soulbond (CR 702.95a): its two triggered abilities.
    abilities: &soulbond::SOULBOND,
    // The ability each creature of the pair has (CR 613.1f, 113.6): its own, so it triggers on that creature's damage and its
    // controller draws. Damage, combat or not, to an opponent of that creature's controller (CR 120.2a-b); the ability triggers
    // on the damage event, while the creature still has it, so it draws though either creature then dies of damage dealt
    // at the same time and the pair breaks (the ruling; CR 603.2, 603.3).
    delayed: &[triggered(
        when_asked(EventMask::DAMAGE, triggers::this_deals_damage_to_opponent),
        |g, item| effects::draw(g, item, 1),
        "Whenever this creature deals damage to an opponent, draw a card.",
    )],
    // "As long as Tandem Lookout is paired with another creature, each of those creatures has ..." (CR 702.95b, 613.1f).
    statics: &[static_ability(
        Layer::Ability,
        soulbond::each_of_the_pair,
        statics::grant_delayed_ability,
        "As long as Tandem Lookout is paired with another creature, each of those creatures has \"Whenever this creature deals damage to an opponent, draw a card.\"",
    )],
    ..oracle::TANDEM_LOOKOUT
};
