use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever a historic creature you control deals combat damage to a player" (CR 700.6, 603.2): Aya is one herself. One trigger
/// for each creature and player, the creature historic as it dealt the damage.
fn a_historic_creature_you_control_hits_a_player(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::Damage { source, .. } = event else { return None };
    if !triggers::is_historic(q, *source) {
        return None;
    }
    triggers::creature_you_control_deals_combat_damage_to_player(q, me, event)
}

/// "Create a 1/1 black Assassin creature token with menace."
fn create_an_assassin(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::ASSASSIN_1_1_BLACK_MENACE, 1)?;
    Ok(())
}

/// Menace and lifelink are core keywords read from its characteristics.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, a_historic_creature_you_control_hits_a_player),
        create_an_assassin,
        "Whenever a historic creature you control deals combat damage to a player, create a 1/1 black Assassin creature token with menace.",
    )],
    ..oracle::AYA_OF_ALEXANDRIA
};

pub static EXTRA: &[&CardDef] = &[&tokens::ASSASSIN_1_1_BLACK_MENACE];
