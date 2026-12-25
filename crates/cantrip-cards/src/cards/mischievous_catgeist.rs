use cantrip_api::*;
use cantrip_mechanics::attach::attached_object;
use cantrip_mechanics::replacements::EXILE_INSTEAD_OF_GRAVEYARD;
use cantrip_mechanics::{disturb, effects, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature deals combat damage to a player, draw a card." (CR 510.3a, 121.1): the front face's own ability, and the
/// one Catlike Curiosity gives the creature it enchants.
const DRAWS_ON_COMBAT_DAMAGE: AbilityDef = triggered(
    triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
    |g, item| effects::draw(g, item, 1),
    "Whenever this creature deals combat damage to a player, draw a card.",
);

pub static BACK: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[static_ability(
        Layer::Ability,
        attached_object,
        statics::grant_delayed_ability,
        "Enchanted creature has \"Whenever this creature deals combat damage to a player, draw a card.\"",
    )],
    delayed: &[DRAWS_ON_COMBAT_DAMAGE],
    replacements: &[EXILE_INSTEAD_OF_GRAVEYARD],
    ..oracle::CATLIKE_CURIOSITY
};

pub static CARD: CardDef = CardDef {
    abilities: &[DRAWS_ON_COMBAT_DAMAGE],
    ways: &[disturb::way(cost("{2}{U}"), "Disturb {2}{U}")],
    back: Some(&BACK),
    ..oracle::MISCHIEVOUS_CATGEIST
};
