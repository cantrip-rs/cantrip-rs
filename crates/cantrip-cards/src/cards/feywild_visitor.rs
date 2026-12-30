use cantrip_api::*;
use cantrip_mechanics::{statics, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever one or more nontoken creatures you control deal combat damage to a player" (CR 510.2, 603.2c): one trigger for
/// each player damaged, whether a creature is a token judged as it deals the damage (CR 111.7).
fn nontoken_creature_deals_combat_damage_to_player(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source, .. } if !q.obj(*source).token => triggers::creature_you_control_deals_combat_damage_to_player(q, me, event),
        _ => None,
    }
}

/// "You create a 1/1 blue Faerie Dragon creature token with flying." (CR 111.1)
fn create_a_faerie_dragon(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::FAERIE_DRAGON, 1)?;
    Ok(())
}

/// The ability is each commander's own, so "you" in it is the commander's controller.
pub static CARD: CardDef = CardDef {
    delayed: &[triggered(
        when_asked(EventMask::DAMAGE, nontoken_creature_deals_combat_damage_to_player),
        create_a_faerie_dragon,
        "Whenever one or more nontoken creatures you control deal combat damage to a player, you create a 1/1 blue Faerie Dragon creature token with flying.",
    )
    .sums_per_subject()],
    statics: &[static_ability(
        Layer::Ability,
        statics::commander_creatures_you_own,
        statics::grant_delayed_ability,
        "Commander creatures you own have \"Whenever one or more nontoken creatures you control deal combat damage to a player, you create a 1/1 blue Faerie Dragon creature token with flying.\"",
    )],
    ..oracle::FEYWILD_VISITOR
};

pub static EXTRA: &[&CardDef] = &[&tokens::FAERIE_DRAGON];
