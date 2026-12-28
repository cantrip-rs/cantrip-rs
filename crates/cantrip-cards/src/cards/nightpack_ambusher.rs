use cantrip_api::*;
use cantrip_mechanics::statics::{other_wolves_and_werewolves_you_control, plus_pt};
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "If you didn't cast a spell this turn" (CR 603.4, 601.2i): the whole turn, whether or not this was on the battlefield,
/// and a countered spell was cast (the rulings, 2019-07-12).
fn you_didnt_cast_a_spell_this_turn(q: &dyn Query, asker: &Asker) -> bool {
    q.history().casts_by(asker.controller).next().is_none()
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::PtModify, other_wolves_and_werewolves_you_control, plus_pt::<1, 1>, "Other Wolves and Werewolves you control get +1/+1.")],
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        tokens::create_a_wolf,
        "At the beginning of your end step, if you didn't cast a spell this turn, create a 2/2 green Wolf creature token.",
    )
    .condition(you_didnt_cast_a_spell_this_turn)],
    ..oracle::NIGHTPACK_AMBUSHER
};

/// The Wolf token it makes.
pub static EXTRA: &[&CardDef] = &[&tokens::WOLF];
