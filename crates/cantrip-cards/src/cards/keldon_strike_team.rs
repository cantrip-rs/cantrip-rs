use cantrip_api::*;
use cantrip_mechanics::history::this_entered_this_turn;
use cantrip_mechanics::kicker::was_kicked;
use cantrip_mechanics::statics::{have_haste, your_creatures};
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, if it was kicked, create two 1/1 white Soldier creature tokens." The trigger goes on the stack
/// only when the creature was kicked (CR 603.4, 702.33d); the tokens are created under its controller's control (CR 111.1, 111.2).
fn create_two_soldiers(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::SOLDIER, 2)?;
    Ok(())
}

/// "As long as this creature entered this turn, creatures you control have haste." The creatures you control (CR 613.1f, layer 6)
/// are asked of the source's controller's creatures, and the condition is asked of the event history on every pass of the layers
/// (CR 611.3a), so the haste holds from the creature's entry until the turn ends, and the creature has it as it enters (CR 614.12).
fn creatures_you_control_while_entered_this_turn(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    your_creatures(view, source, affected, so_far) && this_entered_this_turn(view, source)
}

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{1}{W}")),
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        create_two_soldiers,
        "When this creature enters, if it was kicked, create two 1/1 white Soldier creature tokens.",
    )
    .condition(was_kicked)],
    statics: &[static_ability(
        Layer::Ability,
        creatures_you_control_while_entered_this_turn,
        have_haste,
        "As long as this creature entered this turn, creatures you control have haste.",
    )],
    ..oracle::KELDON_STRIKE_TEAM
};
