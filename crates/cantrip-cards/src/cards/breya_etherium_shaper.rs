use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "When Breya enters, create two 1/1 blue Thopter artifact creature tokens with flying." (CR 111.1)
fn create_two_blue_thopters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::THOPTER_BLUE, 2)?;
    Ok(())
}

static MODAL: ModalDef = modes(&[
    mode(effects::damage_first_target::<3>, "Breya deals 3 damage to target player or planeswalker.")
        .targets(&[targets::PLAYER_OR_PLANESWALKER]),
    mode(effects::target_creature_gets::<-4, -4>, "Target creature gets -4/-4 until end of turn.").targets(&[targets::CREATURE]),
    mode(effects::gain_life_amount::<5>, "You gain 5 life."),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            create_two_blue_thopters,
            "When Breya enters, create two 1/1 blue Thopter artifact creature tokens with flying.",
        ),
        modal_ability(
            cost("{2}").and(sacrifice(2, targets::filters::artifact)),
            &MODAL,
            "{2}, Sacrifice two artifacts: Choose one —\n• Breya deals 3 damage to target player or planeswalker.\n• Target creature gets -4/-4 until end of turn.\n• You gain 5 life.",
        ),
    ],
    ..oracle::BREYA_ETHERIUM_SHAPER
};

pub static EXTRA: &[&CardDef] = &[&tokens::THOPTER_BLUE];
