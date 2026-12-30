use cantrip_api::*;
use cantrip_mechanics::{effects, statics, targets, triggers};
use cantrip_oracle as oracle;

const WARD_3: &str = "Ward {3} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {3}.)";

/// "Target creature has base power and toughness 7/7 until end of turn" (CR 613.4b, 611.2a): the creature is the mode's first target.
fn base_seven_seven(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::set_first_target_base_pt::<7, 7>(g, item)
}

/// "Target creature has base power and toughness 1/1 until end of turn" (CR 613.4b, 611.2a): the creature is the mode's first target.
fn base_one_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::set_first_target_base_pt::<1, 1>(g, item)
}

/// "Choose one or both" (CR 700.2, 115.3): both modes may target one creature, and are carried out in the order printed (CR 608.2c).
static MODAL: ModalDef = modes(&[
    mode(base_seven_seven, "Target creature has base power and toughness 7/7 until end of turn.").targets(&[targets::CREATURE]),
    mode(base_one_one, "Target creature has base power and toughness 1/1 until end of turn.").targets(&[targets::CREATURE]),
])
.choose(1, 2);

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::ward::<3>(WARD_3),
        modal_triggered(
            triggers::THIS_ENTERS_OR_ATTACKS,
            &MODAL,
            "Whenever Storvald enters or attacks, choose one or both \u{2014}\n\u{2022} Target creature has base power and toughness 7/7 until end of turn.\n\u{2022} Target creature has base power and toughness 1/1 until end of turn.",
        ),
    ],
    delayed: &[triggers::ward::<3>(WARD_3)],
    statics: &[static_ability(
        Layer::Ability,
        statics::other_creatures_you_control,
        statics::grant_delayed_ability,
        "Other creatures you control have ward {3}.",
    )],
    ..oracle::STORVALD_FROST_GIANT_JARL
};
