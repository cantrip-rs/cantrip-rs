use cantrip_api::*;
use cantrip_mechanics::select::{self, exactly, Selection};
use cantrip_mechanics::triggers::{THIS_ATTACKS, YOUR_END_STEP};
use cantrip_mechanics::{choose, effects, escape};
use cantrip_oracle as oracle;

/// What the exile asks: what it leads to, the permanent card chosen after.
const ASK: Question = Question::new(
    "Exile",
    "exile cards with four or more card types among them from your graveyard?",
    "Then put a permanent card from among them onto the battlefield with a finality counter on it",
    "Exile",
    "Decline",
);

/// "You may exile any number of cards from your graveyard with four or more card types among them. If you do, put a permanent card
/// from among them onto the battlefield with a finality counter on it" (CR 118.12, 122.6, 608.2c): no target and no "if" on the
/// trigger, so the graveyard is read as the ability resolves. The cards exiled are the ones the payment took, each found as the card it
/// became in exile (CR 400.7).
fn exile_to_put_one_onto_the_battlefield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    if g.may_pay_counted(g.item_asker(item, you), item.object, escape::exile_cards_with_types_among(4), &ASK)?.is_none() {
        return Ok(());
    }
    g.end_sentence();
    let Some(payment) = g.history().resolution_payments(item.serial).last() else { return Ok(()) };
    let exiled: Vec<ObjectId> = g
        .history()
        .resolution_cost_objects(payment, CostPart(0))
        .filter_map(|card| g.obj(card).became)
        .filter(|&card| g.obj(card).zone.is(ZoneKind::Exile))
        .collect();
    let rule = Selection::new(exactly(1)).with(select::PERMANENT_CARD).called("permanent");
    if let Some(&card) = choose::select(g, you, item.object, Purpose::PutOntoBattlefield, exiled, rule)?.first() {
        g.put_onto_battlefield_with_counters(card, you, false, &[(CounterKind::Finality, 1)])?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ATTACKS, effects::you_mill::<3>, "Whenever Winter attacks, mill three cards."),
        triggered(
            YOUR_END_STEP,
            exile_to_put_one_onto_the_battlefield,
            "Delirium \u{2014} At the beginning of your end step, you may exile any number of cards from your graveyard with four or more card types among them. If you do, put a permanent card from among them onto the battlefield with a finality counter on it.",
        ),
    ],
    ..oracle::WINTER_CYNICAL_OPPORTUNIST
};
