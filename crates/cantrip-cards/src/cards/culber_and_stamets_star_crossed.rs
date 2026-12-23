use cantrip_api::*;
use cantrip_mechanics::{effects, mana, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When Culber and Stamets enter, choose one — Put a +1/+1 counter on target creature; or add two mana of any one
/// color." The controller chooses a legal mode as the trigger is put on the stack (CR 603.3c, 700.2b); the selected mode
/// alone has its target (CR 700.2c).
static MODAL: ModalDef = modes(&[
    mode(
        effects::plus_one_counter_on_target,
        "Put a +1/+1 counter on target creature.",
    )
    .targets(&[targets::CREATURE]),
    mode(mana::add_of_any_one_color::<2>, "Add two mana of any one color."),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        THIS_ENTERS,
        &MODAL,
        "When Culber and Stamets enter, choose one — Put a +1/+1 counter on target creature; or add two mana of any one color.",
    ).produces_mana()],
    ..oracle::CULBER_AND_STAMETS_STAR_CROSSED
};
