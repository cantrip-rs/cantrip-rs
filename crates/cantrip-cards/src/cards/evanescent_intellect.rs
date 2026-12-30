use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, effects, statics::has_delayed_ability, targets};
use cantrip_oracle as oracle;

/// "Enchanted creature has \"{1}{U}, {T}: Target player mills three cards.\"" (CR 613.1f, 113.8): the ability is the creature's,
/// so its controller activates it, and {T} and the {1}{U} are that creature's, as Presence of Gond's are.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    delayed: &[ability(cost("{1}{U}").and(TAP), effects::target_player_mills::<3>, "{1}{U}, {T}: Target player mills three cards.")
        .targets(&[targets::PLAYER])],
    statics: &[static_ability(
        Layer::Ability,
        attached_object,
        has_delayed_ability::<0>,
        "Enchanted creature has \"{1}{U}, {T}: Target player mills three cards.\"",
    )],
    ..oracle::EVANESCENT_INTELLECT
};
