use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::haunt::{self, THIS_ENTERS_OR_THE_CREATURE_IT_HAUNTS_DIES};
use cantrip_oracle as oracle;

fn creatures_you_dont_control_get_minus_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    effects::pump_creatures_where(g, item.object, |g, id| g.obj(id).controller != you, -1, -1);
    Ok(())
}

static MODES: ModalDef = modes(&[
    mode(effects::creatures_you_control_get::<1, 1>, "Creatures you control get +1/+1 until end of turn."),
    mode(creatures_you_dont_control_get_minus_one, "Creatures you don't control get -1/-1 until end of turn."),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[
        haunt::trigger("Haunt (When this creature dies, exile it haunting target creature.)"),
        modal_triggered(
            THIS_ENTERS_OR_THE_CREATURE_IT_HAUNTS_DIES,
            &MODES,
            "When this creature enters or the creature it haunts dies, choose one — Creatures you control get +1/+1 until end of turn; or creatures you don't control get -1/-1 until end of turn.",
        ),
    ],
    ..oracle::ORZHOV_PONTIFF
};
