use cantrip_api::*;
use cantrip_mechanics::{effects, select, targets, triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER};
use cantrip_oracle as oracle;

/// "Roll a d20. When you do, ..." (CR 706.2, 603.12): rolling is doing it, so the reflexive ability triggers on every roll,
/// carrying X, the roll's result (with any modifier applied, CR 706.2), as its count; its targets are chosen as it is put on the
/// stack. A d20's result is never below 1 unless something modifies it, and below 0 no set of cards fits the total: then the
/// ability has nothing it can do and is not triggered with a wrong X.
fn roll_then_reanimate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let roll = g.roll_die(item.controller, 20);
    if let Ok(x) = u32::try_from(roll.result) {
        let this = g.card_id(&CARD);
        g.reflexive_trigger_counted(item.object, item.controller, AbilityRef::delayed(this, 0), Target::None, x);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        DEALS_COMBAT_DAMAGE_TO_PLAYER,
        roll_then_reanimate,
        "Whenever this creature deals combat damage to a player, roll a d20. When you do, put any number of target creature cards with total mana value X or less from graveyards onto the battlefield under your control, where X is the result.",
    )],
    // "Any number of target creature cards with total mana value X or less from graveyards" (CR 603.3d, 601.2c, 202.3): chosen as it is put on the stack, from any player's
    // graveyard, X the roll's result; the total is judged again as it resolves (CR 608.2b), and the targets still legal enter
    // together, in one event, under its controller's control (CR 110.2a, 603.6a).
    delayed: &[delayed_trigger(
        effects::return_targets_to_battlefield,
        "When you do, put any number of target creature cards with total mana value X or less from graveyards onto the battlefield under your control, where X is the result.",
    )
    .targets(&[TargetSpec { min: 0, max: TargetSpec::ANY_NUMBER, ..targets::CREATURE_CARD_IN_A_GRAVEYARD }
        .together(select::total_mana_value_at_most(TargetSpec::COUNTED))
        .labelled("Creature cards from graveyards to put onto the battlefield under your control")])],
    ..oracle::ANCIENT_BRASS_DRAGON
};
