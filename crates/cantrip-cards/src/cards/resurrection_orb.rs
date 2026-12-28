use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::delayed::{at_next_end_step_about_what_it_became, return_subject_to_battlefield};
use cantrip_mechanics::statics::have_lifelink;
use cantrip_mechanics::triggers::ATTACHED_CREATURE_DIES_ABOUT_IT;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            ATTACHED_CREATURE_DIES_ABOUT_IT,
            at_next_end_step_about_what_it_became::<0>,
            "Whenever equipped creature dies, return that card to the battlefield under its owner's control at the beginning of the next end step.",
        ),
        equip(mana("{4}"), "Equip {4}"),
    ],
    delayed: &[delayed_trigger(return_subject_to_battlefield, "Return that card to the battlefield under its owner's control at the beginning of the next end step.")],
    statics: &[static_ability(Layer::Ability, attached_object, have_lifelink, "Equipped creature has lifelink.")],
    ..oracle::RESURRECTION_ORB
};
