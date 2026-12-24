use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_mechanics::triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT;
use cantrip_oracle as oracle;

/// "Create that many 0/1 colorless Eldrazi Spawn creature tokens" (CR 111.1): as many as the combat damage this creature dealt the
/// player (the trigger's `damage_amount`), all made together, each with "Sacrifice this token: Add {C}." (CR 111.4).
fn create_that_many_eldrazi_spawn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::ELDRAZI_SPAWN, item.matched_damage_amount())?;
    Ok(())
}

/// Trample comes from the Oracle keywords (CR 702.19). The trigger listens for combat damage dealt to a player (CR 120.3).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        create_that_many_eldrazi_spawn,
        "Whenever this creature deals combat damage to a player, create that many 0/1 colorless Eldrazi Spawn creature tokens. They have \"Sacrifice this token: Add {C}.\"",
    )
    .damage_amount()],
    ..oracle::RAPACIOUS_ONE
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELDRAZI_SPAWN];
