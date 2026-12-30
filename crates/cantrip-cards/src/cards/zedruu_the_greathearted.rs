use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "You gain X life and draw X cards, where X is the number of permanents you own that your opponents control." (CR 108.3, 109.4,
/// 608.2h): counted once, as this resolves, tokens too.
fn gain_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let x = g.state().battlefield().iter().filter(|&&id| g.obj(id).owner == you && g.controller(id) != you).count();
    g.gain_life(you, x as i32);
    g.draw(you, x as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            gain_and_draw,
            "At the beginning of your upkeep, you gain X life and draw X cards, where X is the number of permanents you own that your opponents control.",
        ),
        ability(cost("{U}{R}{W}"), effects::target_opponent_gains_control_of_target, "{U}{R}{W}: Target opponent gains control of target permanent you control.").targets(&[
            targets::OPPONENT.labelled("Opponent who gains control of the permanent"),
            target(targets::permanent_you_control_filter).labelled("Permanent you give away"),
        ]),
    ],
    ..oracle::ZEDRUU_THE_GREATHEARTED
};
