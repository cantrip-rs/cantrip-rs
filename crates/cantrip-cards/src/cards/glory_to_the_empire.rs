use cantrip_api::*;
use cantrip_mechanics::{melee, statics, tokens, triggers};
use cantrip_oracle as oracle;

/// "Creatures you control have melee." (CR 702.121a, 613.1f): the shared melee trigger, granted as this card's delayed ability 0
/// to each creature its controller controls; each creature has its own instance, of which it is the source (CR 113.7), its text
/// read from this card.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        |g, item| tokens::create_one_for_each_opponent(g, item, &tokens::KLINGON),
        "When this enchantment enters, create a number of 2/1 red Klingon Warrior creature tokens with haste equal to the number of opponents you have.",
    )],
    delayed: &[melee::TRIGGER],
    statics: &[static_ability(Layer::Ability, statics::your_creatures, statics::grant_delayed_ability, "Creatures you control have melee.")],
    ..oracle::GLORY_TO_THE_EMPIRE
};

pub static EXTRA: &[&CardDef] = &[&tokens::KLINGON];
