use cantrip_api::*;
use cantrip_mechanics::{partner_with, pump, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, it gets +X/+0 until end of turn, where X is the greatest power among tapped creatures your
/// opponents control." X is worked out as the ability resolves (CR 608.2h), over the creatures each opponent controls then
/// (CR 102.2); with no tapped creature it is 0, and a negative power counts as 0 (CR 107.1b).
fn pump_by_greatest_tapped_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = g
        .state()
        .opponents(item.controller)
        .flat_map(|opponent| g.permanents_of(opponent))
        .filter(|&id| g.obj(id).tapped && g.chars(id).is(CardType::Creature))
        .filter_map(|id| g.chars(id).power)
        .max()
        .unwrap_or(0)
        .max(0);
    pump(g, item.object, item.object, x, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        partner_with!("Proud Mentor", "Partner with Proud Mentor (When this creature enters, target player may put Proud Mentor into their hand from their library, then shuffle.)"),
        triggered(triggers::THIS_ATTACKS, pump_by_greatest_tapped_power, "Whenever this creature attacks, it gets +X/+0 until end of turn, where X is the greatest power among tapped creatures your opponents control."),
    ],
    ..oracle::IMPETUOUS_PROTEGE
};
