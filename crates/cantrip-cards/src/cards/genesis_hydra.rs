use cantrip_api::*;
use cantrip_mechanics::casualty;
use cantrip_mechanics::choose;
use cantrip_mechanics::effects;
use cantrip_mechanics::select::{self, Selection};
use cantrip_mechanics::top_of_library;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "When you cast this spell, reveal the top X cards of your library. You may put a nonland permanent card with mana value X or
/// less from among them onto the battlefield. Then shuffle the rest into your library." (CR 603.2, 401.2, 701.24). X is the
/// spell's X, read from the spell as it is cast (CR 107.3).
fn reveal_x_and_put_a_nonland_permanent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let player = item.controller;
    let x = casualty::x(g, item);
    let looked = top_of_library(g, player, x as usize);
    if !looked.is_empty() {
        g.reveal(player, &looked);
        let rule = Selection::new(select::up_to(1)).with(select::PERMANENT_CARD).with(select::NONLAND).with(select::mana_value_at_most(x))
            .called("nonland permanent card with mana value X or less");
        let chosen = choose::select(g, player, item.object, Purpose::PutOntoBattlefield, looked, rule)?;
        for card in chosen {
            g.put_onto_battlefield(card, player, false)?;
        }
    }
    g.shuffle(player);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_x_counters::<{ CounterKind::PlusOne as usize }>),
    abilities: &[triggered(
        triggers::CAST_THIS_SPELL,
        reveal_x_and_put_a_nonland_permanent,
        "When you cast this spell, reveal the top X cards of your library. You may put a nonland permanent card with mana value X or less from among them onto the battlefield. Then shuffle the rest into your library.",
    )],
    ..oracle::GENESIS_HYDRA
};
