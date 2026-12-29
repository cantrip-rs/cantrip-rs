use cantrip_api::*;
use cantrip_mechanics::{attach, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "Target opponent gains control of this creature unless you sacrifice a land" (CR 118.12a, 608.2b, 611.2a, 613.1b), an ability of the
/// enchanted creature: its controller, "you", may sacrifice any land they control, and is not asked without one (CR 118.3). The change of
/// control has no end, and lasts when the Aura is gone.
fn target_opponent_gains_control_unless_a_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    static QUESTION: Question =
        Question::new("Pay", "pay {cost}?", "If you don't, the targeted opponent gains control of {subject}", "Pay {cost}", "Don't pay").no_default();
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    if !g.may_pay(g.item_asker(item, item.controller), item.object, sacrifice(1, targets::filters::land), &QUESTION)? {
        g.gain_control(item.object, item.object, opponent, Duration::Indefinite);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[static_ability(
        Layer::Ability,
        attach::attached_object,
        statics::grant_delayed_ability,
        "Enchanted creature has \"At the beginning of your upkeep, target opponent gains control of this creature unless you sacrifice a land.\"",
    )],
    delayed: &[triggered(
        triggers::YOUR_UPKEEP,
        target_opponent_gains_control_unless_a_land,
        "At the beginning of your upkeep, target opponent gains control of this creature unless you sacrifice a land.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::CUSTODY_BATTLE
};
