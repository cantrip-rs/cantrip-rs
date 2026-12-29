use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("PayEnergyToChoose", "pay {cost} to choose one?", "This creature gains vigilance and lifelink, or your other creatures get +1/+1", "Pay {cost}", "Don't pay");

/// "This creature gains vigilance and lifelink until end of turn." (CR 611.2a)
fn gains_vigilance_and_lifelink(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_effect(
        item.object,
        item.object,
        EffectKind::AddKeywords(Keywords::of(&[Keyword::Vigilance, Keyword::Lifelink])),
        Duration::EndOfTurn,
    );
    Ok(())
}

/// "Choose one" (CR 700.2b): as the reflexive ability goes on the stack.
static MODES: ModalDef = modes(&[
    mode(gains_vigilance_and_lifelink, "This creature gains vigilance and lifelink until end of turn."),
    mode(effects::other_creatures_you_control_get::<1, 1>, "Other creatures you control get +1/+1 until end of turn."),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::you_get_energy::<3>, "When this creature enters, you get {E}{E}{E} (three energy counters)."),
        triggered(
            triggers::BEGINNING_OF_YOUR_COMBAT,
            |g, item| effects::may_pay_then_when_you_do(g, item, &CARD, Cost::pay_energy(2), &PAY),
            "At the beginning of combat on your turn, you may pay {E}{E}. When you do, choose one \u{2014}\n\u{2022} This creature gains vigilance and lifelink until end of turn.\n\u{2022} Other creatures you control get +1/+1 until end of turn.",
        ),
    ],
    delayed: &[modal_delayed_trigger(
        &MODES,
        "When you do, choose one \u{2014}\n\u{2022} This creature gains vigilance and lifelink until end of turn.\n\u{2022} Other creatures you control get +1/+1 until end of turn.",
    )],
    ..oracle::VOLTSTORM_ANGEL
};
