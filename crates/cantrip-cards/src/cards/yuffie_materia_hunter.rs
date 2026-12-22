use cantrip_api::*;
use cantrip_mechanics::{attach, effects, ninjutsu, targets, triggers};
use cantrip_oracle as oracle;

/// "Gain control of target noncreature artifact for as long as you control Yuffie. Then you may attach an Equipment you control to
/// Yuffie." (CR 611.2b, 701.3a): an Equipment just gained may be the one attached. With the target illegal the whole ability does
/// nothing (CR 608.2b); with Yuffie gone nothing is gained (CR 611.2b) and there is nothing to attach to.
fn steal_then_may_attach_equipment(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::gain_control_of_target_while_you_control_source(g, item)?;
    attach::may_attach_an_equipment_you_control_to(g, item.controller, item.object, item.object)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ninjutsu::ninjutsu(
            mana("{1}{R}"),
            "Ninjutsu {1}{R} ({1}{R}, Return an unblocked attacker you control to hand: Put this card onto the battlefield from your hand tapped and attacking.)",
        ),
        triggered(
            triggers::THIS_ENTERS,
            steal_then_may_attach_equipment,
            "When Yuffie enters, gain control of target noncreature artifact for as long as you control Yuffie. Then you may attach an Equipment you control to Yuffie.",
        )
        .targets(&[targets::NONCREATURE_ARTIFACT]),
    ],
    ..oracle::YUFFIE_MATERIA_HUNTER
};
