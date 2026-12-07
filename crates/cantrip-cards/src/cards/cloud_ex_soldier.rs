use cantrip_api::*;
use cantrip_mechanics::attach::is_equipped;
use cantrip_mechanics::triggers::{THIS_ATTACKS, THIS_ENTERS};
use cantrip_mechanics::{targets, tokens};
use cantrip_oracle as oracle;

/// "When Cloud enters, attach up to one target Equipment you control to it" (CR 701.3a): it does nothing if no Equipment was
/// chosen or it is no longer legal (CR 608.2b); an Equipment that cannot be attached to Cloud stays where it is (CR 701.3b,
/// the ruling).
fn attach_equipment_to_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(equipment) = targets::object(g, item, 0) {
        g.attach(equipment, item.object);
    }
    Ok(())
}

/// "Whenever Cloud attacks, draw a card for each equipped attacking creature you control (CR 301.5a, 508.1k). Then if Cloud has
/// power 7 or greater, create two Treasure tokens (CR 111.10a)": the creatures are counted as the ability resolves, for the
/// ability's controller (who controlled Cloud as it attacked, CR 603.3a), and Cloud's power is read after the cards are drawn
/// (CR 608.2c), as it last existed if it has left the battlefield (CR 608.2h).
fn draw_then_treasures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let equipped = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| g.chars(id).is(CardType::Creature) && g.is_attacking(id) && is_equipped(&*g, id))
        .count();
    g.draw(item.controller, equipped as u32);
    if g.chars(item.object).power.unwrap_or(0) >= 7 {
        tokens::create_by_rule(g, item.controller, &tokens::TREASURE, 2, false)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, attach_equipment_to_this, "When Cloud enters, attach up to one target Equipment you control to it.")
            .targets(&[up_to_one(targets::EQUIPMENT_YOU_CONTROL.filter).labelled("Equipment to attach")]),
        triggered(
            THIS_ATTACKS,
            draw_then_treasures,
            "Whenever Cloud attacks, draw a card for each equipped attacking creature you control. Then if Cloud has power 7 or greater, create two Treasure tokens.",
        ),
    ],
    ..oracle::CLOUD_EX_SOLDIER
};
