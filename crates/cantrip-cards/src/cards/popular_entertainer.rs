use cantrip_api::*;
use cantrip_mechanics::{goad, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "Commander creatures you own" (CR 903.3, 108.3, 613.1f): a commander that the earlier layers left a creature, whoever controls it.
fn commander_creatures_you_own(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    let object = q.state().obj(affected);
    so_far.is(CardType::Creature) && object.commander && object.owner == q.controller(source)
}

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
        commander_creatures_you_own,
        statics::grant_delayed_ability,
        "Commander creatures you own have \"Whenever one or more creatures you control deal combat damage to a player, goad target creature that player controls.\"",
    )],
    ..oracle::POPULAR_ENTERTAINER
};
