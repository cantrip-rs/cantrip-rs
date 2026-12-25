use cantrip_api::*;
use cantrip_mechanics::{goad, statics, targets, triggers};
use cantrip_oracle as oracle;

/// The ability is each commander's own, so "you" in it is the commander's controller. "Whenever one or more creatures you control
/// deal combat damage to a player" (CR 603.2c) is one trigger for each player damaged.
pub static CARD: CardDef = CardDef {
    delayed: &[triggered(
        when_asked(EventMask::DAMAGE, triggers::creature_you_control_deals_combat_damage_to_player),
        goad::goad_first_target,
        "Whenever one or more creatures you control deal combat damage to a player, goad target creature that player controls.",
    )
    .targets(&[target(targets::creature_that_player_controls)])
    .sums_per_subject()],
    statics: &[static_ability(
        Layer::Ability,
        statics::commander_creatures_you_own,
        statics::grant_delayed_ability,
        "Commander creatures you own have \"Whenever one or more creatures you control deal combat damage to a player, goad target creature that player controls.\"",
    )],
    ..oracle::POPULAR_ENTERTAINER
};
