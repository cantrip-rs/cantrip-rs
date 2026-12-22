use cantrip_api::*;
use cantrip_mechanics::{effects, statics::grant_delayed_ability, triggers};
use cantrip_oracle as oracle;

/// "Other enchantments": each enchantment on the battlefield but the Flux itself, whoever controls it (CR 613.1f, 109.5). Its type
/// is read as the earlier layers left it (CR 613.1d).
fn other_enchantments(_: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    affected != source && so_far.is(CardType::Enchantment)
}

/// "Other enchantments have "At the beginning of your upkeep, sacrifice this enchantment unless you pay {2}."" A static ability
/// (CR 604.1) that gives each affected enchantment the card's delayed ability in layer 6 (CR 613.1f, 611.3a). It lasts for as
/// long as the Flux is on the battlefield (CR 611.3b), so the granted ability is gone when it leaves.
pub static CARD: CardDef = CardDef {
    delayed: &[triggered(
        triggers::YOUR_UPKEEP,
        |g, item| effects::sacrifice_this_unless_pay(g, item, cost("{2}")),
        "At the beginning of your upkeep, sacrifice this enchantment unless you pay {2}.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        other_enchantments,
        grant_delayed_ability,
        "Other enchantments have \"At the beginning of your upkeep, sacrifice this enchantment unless you pay {2}.\"",
    )],
    ..oracle::AURA_FLUX
};
