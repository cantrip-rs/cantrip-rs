use cantrip_api::*;
use cantrip_mechanics::{clash, targets, triggers};
use cantrip_oracle as oracle;

/// "Clash with an opponent. If you win, gain control of enchanted creature. Otherwise, that player gains control of enchanted
/// creature." (CR 701.30, 613.1b): "otherwise" is any clash you didn't win, one nobody won included, and "that player" the
/// opponent clashed with. The control lasts: it is no static ability of the Aura (CR 611.2a). The creature is the one the Aura is
/// attached to, or was as it left the battlefield (CR 608.2h).
fn clash_for_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let clash = clash::with_an_opponent(g, item)?;
    let taker = if clash.won { Some(item.controller) } else { clash.opponent };
    if let (Some(player), Some(creature)) = (taker, g.obj(item.object).attached_to) {
        g.gain_control(item.object, creature, player, Duration::Indefinite);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        clash_for_control,
        "At the beginning of your end step, clash with an opponent. If you win, gain control of enchanted creature. Otherwise, that player gains control of enchanted creature.",
    )],
    ..oracle::CAPTIVATING_GLANCE
};
