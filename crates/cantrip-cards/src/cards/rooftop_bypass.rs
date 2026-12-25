use cantrip_api::*;
use cantrip_mechanics::tokens::{self, ASSASSIN_1_1_BLACK_MENACE};
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "Whenever one or more nontoken creatures you control deal combat damage to a player" (CR 510.2, 603.2c): the player damaged
/// is the trigger's subject, so the batch of damage to each player fires once. Whether a creature is a token is judged as the
/// damage is dealt (CR 111.7), and damage of 0 is no damage dealt (CR 120.8).
fn nontoken_creature_deals_combat_damage_to_player(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source, .. } if !q.obj(*source).token => triggers::creature_you_control_deals_combat_damage_to_player(q, me, event),
        _ => None,
    }
}

/// "Create a 1/1 black Assassin creature token with menace." (CR 111.1, 111.4).
fn create_an_assassin(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &ASSASSIN_1_1_BLACK_MENACE, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, nontoken_creature_deals_combat_damage_to_player),
        create_an_assassin,
        "Whenever one or more nontoken creatures you control deal combat damage to a player, create a 1/1 black Assassin creature token with menace.",
    )
    .sums_per_subject()],
    ..oracle::ROOFTOP_BYPASS
};

pub static EXTRA: &[&CardDef] = &[&ASSASSIN_1_1_BLACK_MENACE];
