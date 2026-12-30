use cantrip_api::*;
use cantrip_mechanics::effects::each_gains_haste_until_end_of_turn;
use cantrip_mechanics::library;
use cantrip_mechanics::statics::{colored_creatures_you_control, plus_pt};
use cantrip_oracle as oracle;

/// "Exile all creatures you control. At the beginning of the next combat, return those cards ..." (CR 603.7, 603.7c, 101.4):
/// the creatures leave together, and the delayed ability carries the cards they became. A token ceases to exist (CR 111.7).
fn exile_your_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    let exiled = g.exile_all(&creatures);
    g.delayed_trigger_about(
        DelayedWhen::Step { step: Step::BeginCombat, on_turn_of: None },
        item.object,
        item.controller,
        AbilityRef::delayed(item.ability.card, 0),
        &exiled,
    );
    Ok(())
}

/// "... return those cards to the battlefield under their owner's control and those creatures gain haste until end of turn"
/// (CR 110.2a, 400.7): those still exiled enter together, and the ones that are creatures gain haste.
fn return_them_with_haste(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = library::still_exiled(g, g.event_objects(item));
    let entering: Vec<(ObjectId, PlayerId)> = cards.into_iter().map(|card| (card, g.obj(card).owner)).collect();
    let entered = g.put_all_onto_battlefield(&entering)?;
    let creatures: Vec<ObjectId> = entered.into_iter().filter(|&id| g.is_on_battlefield(id) && g.chars(id).is(CardType::Creature)).collect();
    each_gains_haste_until_end_of_turn(g, item, &creatures);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::PtModify, colored_creatures_you_control::<{ Color::Red as u8 }>, plus_pt::<1, 0>, "Red creatures you control get +1/+0."),
        static_ability(Layer::PtModify, colored_creatures_you_control::<{ Color::White as u8 }>, plus_pt::<0, 1>, "White creatures you control get +0/+1."),
    ],
    abilities: &[ability(
        cost("{R}{W}").and(EXILE_THIS),
        exile_your_creatures,
        "{R}{W}, Exile this enchantment: Exile all creatures you control. At the beginning of the next combat, return those cards to the battlefield under their owner's control and those creatures gain haste until end of turn.",
    )],
    delayed: &[delayed_trigger(return_them_with_haste, "At the beginning of the next combat, return those cards to the battlefield under their owner's control and those creatures gain haste until end of turn.")],
    ..oracle::LEGIONS_INITIATIVE
};
