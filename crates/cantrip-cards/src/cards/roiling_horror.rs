use cantrip_api::*;
use cantrip_mechanics::{suspend, targets, triggers};
use cantrip_oracle as oracle;

/// "Roiling Horror's power and toughness are each equal to your life total minus the life total of an opponent with the most
/// life." (CR 604.3, 613.4a): below zero when they have more (CR 107.1b), so it dies.
fn power_and_toughness_are_your_lead(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let state = q.state();
    let you = q.controller(source);
    let most = state.opponents(you).map(|p| state.player(p).life).max().unwrap_or(0);
    let lead = state.player(you).life - most;
    chars.power = Some(lead);
    chars.toughness = Some(lead);
}

/// "Target player loses 1 life and you gain 1 life." (CR 119.3): nothing if the target is illegal (CR 608.2b).
fn drain_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = targets::player(g, item, 0) {
        let you = item.controller;
        instruction(g, |g| {
            g.lose_life(player, 1);
            g.gain_life(you, 1);
        });
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[characteristic_defining(
        Layer::PtDefine,
        power_and_toughness_are_your_lead,
        "Roiling Horror's power and toughness are each equal to your life total minus the life total of an opponent with the most life.",
    )
    .lost_pt(0, 0)],
    abilities: &[
        suspend::x_ability(mana("{X}{B}{B}{B}"), "Suspend X\u{2014}{X}{B}{B}{B}. X can't be 0."),
        triggered(
            triggers::TIME_COUNTER_REMOVED_FROM_THIS_IN_EXILE,
            drain_one,
            "Whenever a time counter is removed from this card while it's exiled, target player loses 1 life and you gain 1 life.",
        )
        .targets(&[targets::PLAYER]),
    ],
    suspend: Some(SuspendDef { count: 0, cost: mana("{X}{B}{B}{B}") }),
    x_cant_be_zero: true,
    ..oracle::ROILING_HORROR
};
