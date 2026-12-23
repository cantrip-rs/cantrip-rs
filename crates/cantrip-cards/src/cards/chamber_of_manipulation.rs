use cantrip_api::*;
use cantrip_mechanics::{attach, statics, targets};
use cantrip_oracle as oracle;

/// "Gain control of target creature until end of turn" (CR 611.2b).
fn gain_control_until_end_of_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.gain_control(item.object, creature, item.controller, Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        attach::attached_object,
        statics::grant_delayed_ability,
        "Enchanted land has \"{T}, Discard a card: Gain control of target creature until end of turn.\"",
    )],
    delayed: &[ability(
        TAP.and(discard_cards(1)),
        gain_control_until_end_of_turn,
        "{T}, Discard a card: Gain control of target creature until end of turn.",
    )
    .targets(&[targets::CREATURE])],
    enchant: Some(targets::LAND),
    ..oracle::CHAMBER_OF_MANIPULATION
};
