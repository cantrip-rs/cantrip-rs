use cantrip_api::*;
use cantrip_mechanics::delayed;
use cantrip_oracle as oracle;

/// "Exile each creature you control. Return those cards to the battlefield under their owner's control at the beginning of the next end
/// step." (CR 603.7, 400.7): the creatures you control as it resolves, exiled together (CR 608.2f, 101.4). A token among them ceases to
/// exist and does not return (CR 111.7). The cards the delayed ability carries come back at the next end step, each under its owner's
/// control (CR 110.2a), and only if still exiled (CR 603.7c).
fn exile_your_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    let exiled = g.exile_all(&creatures);
    delayed::at_next_end_step_about(g, item, 0, &exiled);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], exile_your_creatures),
    delayed: &[delayed_trigger(delayed::return_exiled_to_battlefield, "Return those cards to the battlefield under their owner's control at the beginning of the next end step.")],
    ..oracle::GHOSTWAY
};
