use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature is dealt damage, create that many 1/1 green Insect creature tokens with flying and deathtouch." (CR 120.2,
/// 603.2c, 111.1): "that many" is the damage dealt at once, the trigger's matched damage amount (`.damage_amount()`), lethal damage
/// included (the creature is still on the battlefield when the damage is dealt). Simultaneous damage is one trigger for the total.
fn insects_equal_to_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::INSECT_GREEN_FLYING_DEATHTOUCH, item.matched_damage_amount())?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DEALT_DAMAGE,
        insects_equal_to_damage,
        "Whenever this creature is dealt damage, create that many 1/1 green Insect creature tokens with flying and deathtouch.",
    )
    .damage_amount()],
    ..oracle::HORNET_NEST
};

pub static EXTRA: &[&CardDef] = &[&tokens::INSECT_GREEN_FLYING_DEATHTOUCH];
