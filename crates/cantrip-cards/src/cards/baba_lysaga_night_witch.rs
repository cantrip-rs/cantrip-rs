use cantrip_api::pay::{Act, Does, PayRule, Take, Zones};
use cantrip_api::*;
use cantrip_mechanics::{card_types_among, effects};
use cantrip_oracle as oracle;

/// "Sacrifice up to three permanents" as a cost (CR 118.3, 601.2h by way of 602.2b, 701.21a): any number from none to three of the
/// permanents the player controls, Baba Lysaga among them, sacrificed together.
static SACRIFICE_UP_TO: PayRule = PayRule {
    does: Does::new(Act::Remove, Zones::BATTLEFIELD, Zones::GRAVEYARD).counting(),
    takes: |q, p| Take { from: p.permanents(q), rule: Selection::new(Count::UpTo(p.n)), slots: Vec::new() },
    pay: |g, p, chosen| Ok(g.pay_with_permanents(p.payer(), PermanentAction::Sacrifice, chosen, None).then(|| chosen.to_vec())),
    words: |_, _| "Sacrifice up to three permanents".into(),
    ..PayRule::NOTHING
};

/// "If there were three or more card types among the sacrificed permanents, each opponent loses 3 life, you gain 3 life, and you draw
/// three cards." (CR 205.2a, 608.2h): the permanents this activation's cost sacrificed (`Query::cost_objects`), as they last were on
/// the battlefield; one permanent of three types is enough, and supertypes and subtypes are no card types.
fn drain_and_draw_if_three_card_types(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if card_types_among(g, g.cost_objects(item)) >= 3 {
        effects::each_opponent_loses_life_you_gain_life::<3>(g, item)?;
        g.draw(item.controller, 3);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP.and(part(&SACRIFICE_UP_TO, 3)),
        drain_and_draw_if_three_card_types,
        "{T}, Sacrifice up to three permanents: If there were three or more card types among the sacrificed permanents, each opponent loses 3 life, you gain 3 life, and you draw three cards.",
    )],
    ..oracle::BABA_LYSAGA_NIGHT_WITCH
};
