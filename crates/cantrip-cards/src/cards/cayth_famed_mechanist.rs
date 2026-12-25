use cantrip_api::*;
use cantrip_mechanics::{fabricate, populate, statics, tokens};
use cantrip_oracle as oracle;

/// "Proliferate." (CR 701.34a): the ability's controller chooses any number of permanents and players with a counter.
fn proliferate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.proliferate(item.controller, item.object)
}

static MODAL: ModalDef = modes(&[mode(populate::populate, "Populate."), mode(proliferate, "Proliferate.")]);

pub static EXTRA: &[&CardDef] = &[&tokens::SERVO];

pub static CARD: CardDef = CardDef {
    abilities: &[
        fabricate::TRIGGER_1,
        modal_ability(
            cost("{2}").and(TAP),
            &MODAL,
            "{2}, {T}: Choose one \u{2014} \u{2022} Populate. \u{2022} Proliferate.",
        ),
    ],
    delayed: &[fabricate::TRIGGER_1],
    statics: &[static_ability(
        Layer::Ability,
        statics::other_nontoken_creatures_you_control,
        statics::grant_delayed_ability,
        "Other nontoken creatures you control have fabricate 1.",
    )],
    ..oracle::CAYTH_FAMED_MECHANIST
};
