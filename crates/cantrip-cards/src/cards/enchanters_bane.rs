use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

static SACRIFICE: Question = Question::new("SacrificeOrTakeDamage", "sacrifice the targeted enchantment?", "Otherwise it deals damage equal to its mana value to you", "Sacrifice it", "Take the damage").no_default();

/// "Target enchantment deals damage equal to its mana value to its controller unless that player sacrifices it" (CR 608.2d,
/// 118.12, 701.21a): its controller, not its owner or this card's, chooses as this resolves; one that can't be sacrificed
/// isn't offered (CR 118.3). The enchantment is the source of the damage (CR 120.1).
fn damage_unless_sacrificed(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(enchantment) = targets::object(g, item, 0) else { return Ok(()) };
    let player = g.controller(enchantment);
    if g.can_sacrifice(player, enchantment)
        && effects::ask_may(g, player, item.object, Purpose::Ask(&SACRIFICE))?
        && !g.sacrifice(player, &[enchantment]).is_empty()
    {
        return Ok(());
    }
    let value = g.mana_value(enchantment);
    g.damage(enchantment, Target::Player(player), value);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        damage_unless_sacrificed,
        "At the beginning of your end step, target enchantment deals damage equal to its mana value to its controller unless that player sacrifices it.",
    )
    .targets(&[targets::ENCHANTMENT])],
    ..oracle::ENCHANTERS_BANE
};
