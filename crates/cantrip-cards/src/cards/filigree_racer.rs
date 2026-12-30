use cantrip_api::*;
use cantrip_mechanics::crew::crew;
use cantrip_mechanics::{effects, jump_start, targets, triggers};
use cantrip_oracle as oracle;

static PAY: Question = Question::new("PayEnergy", "pay {cost} so target instant or sorcery card in your graveyard gains jump-start?", "", "Pay {cost}", "Don't pay");

/// "Whenever this Vehicle attacks, you may pay {E}{E}. When you do, ..." (CR 118.12, 603.12): the card is targeted after the payment.
fn may_pay_two_energy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::may_pay_then_when_you_do(g, item, &CARD, Cost::pay_energy(2), &PAY)
}

/// "Target instant or sorcery card in your graveyard gains jump-start until end of turn" (CR 702.133a): the card's delayed ability 1.
fn it_gains_jump_start(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    jump_start::first_target_gains_it(g, item, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::you_get_energy::<4>, "When this Vehicle enters, you get {E}{E}{E}{E} (four energy counters)."),
        triggered(
            triggers::THIS_ATTACKS,
            may_pay_two_energy,
            "Whenever this Vehicle attacks, you may pay {E}{E}. When you do, target instant or sorcery card in your graveyard gains jump-start until end of turn. (You may cast that card from your graveyard by discarding a card in addition to paying its other costs. Then exile it.)",
        ),
        crew(1, "Crew 1"),
    ],
    delayed: &[
        delayed_trigger(it_gains_jump_start, "When you do, target instant or sorcery card in your graveyard gains jump-start until end of turn.")
            .targets(&[targets::INSTANT_OR_SORCERY_IN_YOUR_GRAVEYARD]),
        jump_start::GIVEN,
    ],
    lasting_ways: &[jump_start::GIVEN_WAY],
    granted_replacements: &[jump_start::EXILED_AS_IT_LEAVES_THE_STACK.text("Then exile it.")],
    ..oracle::FILIGREE_RACER
};
