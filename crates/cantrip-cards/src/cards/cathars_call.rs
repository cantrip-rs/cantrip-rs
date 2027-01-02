use cantrip_api::*;
use cantrip_mechanics::{attach, statics, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Enchanted creature has vigilance and 'At the beginning of your end step, create a 1/1 white Human creature token.'" (CR
/// 613.1f, layer 6): the ability is the creature's, so "your" and who creates the token are the creature's controller (CR
/// 113.6, the ruling). It is the card's delayed ability 0, which the Aura gives.
fn have_vigilance_and_the_ability(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    statics::have_vigilance(view, source, chars);
    statics::grant_delayed_ability(view, source, chars);
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    delayed: &[triggered(
        triggers::YOUR_END_STEP,
        tokens::create_humans::<1>,
        "At the beginning of your end step, create a 1/1 white Human creature token.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        attach::attached_object,
        have_vigilance_and_the_ability,
        "Enchanted creature has vigilance and \"At the beginning of your end step, create a 1/1 white Human creature token.\"",
    )],
    ..oracle::CATHARS_CALL
};

pub static EXTRA: &[&CardDef] = &[&tokens::HUMAN];
