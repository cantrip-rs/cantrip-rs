use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("DrawCard", "pay {cost} to draw a card and have each opponent lose 1 life?", "", "Pay {cost}", "Don't pay");

/// "You may pay {1}. If you do, draw a card and each opponent loses 1 life." (CR 118.12, 121.1, 119.3)
fn may_pay_to_draw_and_drain(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{1}"), &PAY)? {
        effects::draw(g, item, 1)?;
        effects::each_opponent_loses_1_life(g, item)?;
    }
    Ok(())
}

/// "If Oloro is in the command zone" (CR 603.4): asked as the ability triggers and again as it resolves, of the object it
/// triggered from, which is another once it has been cast (CR 400.7).
fn in_the_command_zone(q: &dyn Query, asker: &Asker) -> bool {
    is_live(q, asker.source) && q.obj(asker.source).zone.is(ZoneKind::Command)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::YOUR_UPKEEP, effects::gain_life_amount::<2>, "At the beginning of your upkeep, you gain 2 life."),
        triggered(
            triggers::YOU_GAIN_LIFE,
            may_pay_to_draw_and_drain,
            "Whenever you gain life, you may pay {1}. If you do, draw a card and each opponent loses 1 life.",
        ),
        triggered(
            triggers::YOUR_UPKEEP,
            effects::gain_life_amount::<2>,
            "At the beginning of your upkeep, if Oloro is in the command zone, you gain 2 life.",
        )
        .condition(in_the_command_zone)
        .functions_in(ZoneKinds::of(&[ZoneKind::Command])),
    ],
    ..oracle::OLORO_AGELESS_ASCETIC
};
