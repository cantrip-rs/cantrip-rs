use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::{CREATURE_DIES, YOUR_FIRST_MAIN_PHASE};
use cantrip_oracle as oracle;

/// "At the beginning of your first main phase, add {B} for each charge counter on this enchantment" (CR 106.4).
fn add_black(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let n = g.obj(item.object).counters(CounterKind::Charge);
    g.add_mana(item.controller, Mana::B, n.max(0) as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            CREATURE_DIES,
            effects::counters_on_self::<{ CounterKind::Charge as usize }, 1>,
            "Whenever a creature dies, put a charge counter on this enchantment.",
        ),
        triggered(
            YOUR_FIRST_MAIN_PHASE,
            add_black,
            "At the beginning of your first main phase, add {B} for each charge counter on this enchantment.",
        ).produces_mana(),
    ],
    ..oracle::BLACK_MARKET
};
