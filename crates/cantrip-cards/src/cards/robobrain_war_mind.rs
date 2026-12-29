use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("PayEnergyToDraw", "pay {cost} to draw a card?", "", "Pay {cost}", "Don't pay");

/// "You get an amount of {E} equal to the number of artifact creatures you control." (CR 107.14, 608.2h): this one among them while it is
/// still there.
fn energy_for_artifact_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let count = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| {
            let chars = g.chars(id);
            chars.is(CardType::Artifact) && chars.is(CardType::Creature)
        })
        .count();
    g.change_energy(item.controller, count as i32);
    Ok(())
}

/// "You may pay {E}{E}{E}. If you do, draw a card." (CR 118.12, 107.14)
fn may_pay_to_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, Cost::pay_energy(3), &PAY)? {
        effects::draw(g, item, 1)?;
    }
    Ok(())
}

/// "Robobrain War Mind's power is equal to the number of cards in your hand." (CR 208.2a, 604.3, 613.4a): read live as the hand changes.
fn power_is_cards_in_your_hand(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    chars.power = Some(q.state().zone(Zone::hand(q.controller(source))).len() as i32);
}

pub static CARD: CardDef = CardDef {
    statics: &[characteristic_defining(
        Layer::PtDefine,
        power_is_cards_in_your_hand,
        "Robobrain War Mind's power is equal to the number of cards in your hand.",
    )
    .lost_pt(0, 5)],
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            energy_for_artifact_creatures,
            "When this creature enters, you get an amount of {E} (energy counters) equal to the number of artifact creatures you control.",
        ),
        triggered(triggers::THIS_ATTACKS, may_pay_to_draw, "Whenever this creature attacks, you may pay {E}{E}{E}. If you do, draw a card."),
    ],
    ..oracle::ROBOBRAIN_WAR_MIND
};
