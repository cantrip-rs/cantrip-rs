use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::{LANDFALL, THIS_ENTERS}};
use cantrip_oracle as oracle;

/// "Exile up to three target lands you control, then return them to the battlefield tapped under their owner's control" (CR 608.2c,
/// 400.7, 110.5b): every land still legal as it resolves (CR 608.2b) is exiled at once, then all return tapped as new objects under
/// their owners' control. A token does not return (CR 111.8). Kept on this card while only Gandalf prints the several-target form;
/// `exile_first_target_then_return_tapped` is the one-target form.
fn exile_lands_then_return_them_tapped(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let lands = targets::legal_objects(g, item);
    let returning: Vec<(ObjectId, PlayerId, bool)> = g
        .exile_all(&lands)
        .into_iter()
        .filter(|&card| !g.obj(card).token && g.obj(card).zone.is(ZoneKind::Exile))
        .map(|card| (card, g.obj(card).owner, true))
        .collect();
    g.put_all_onto_battlefield_as(&returning)?;
    Ok(())
}

/// "Draw a card and put a +1/+1 counter on Gandalf" (CR 608.2c): in that order. The card is drawn whatever became of Gandalf, and
/// the counter goes on only while it is still the permanent that triggered (CR 400.7).
fn draw_a_card_and_put_a_plus_one_counter_on_gandalf(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw_a_card(g, item)?;
    effects::plus_one_counter_on_this(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            exile_lands_then_return_them_tapped,
            "When Gandalf enters, exile up to three target lands you control, then return them to the battlefield tapped under their owner's control.",
        )
        .targets(&[targets::LAND_YOU_CONTROL.between(0, 3)]),
        triggered(
            LANDFALL,
            draw_a_card_and_put_a_plus_one_counter_on_gandalf,
            "Landfall \u{2014} Whenever a land you control enters, draw a card and put a +1/+1 counter on Gandalf.",
        ),
    ],
    ..oracle::GANDALF_SHADOWS_FOE
};
