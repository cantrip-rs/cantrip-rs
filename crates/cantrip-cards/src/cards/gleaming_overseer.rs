use cantrip_api::*;
use cantrip_mechanics::{amass, statics, tokens, triggers};
use cantrip_oracle as oracle;

/// "Zombie tokens you control" (CR 111.1, 613.1f): tokens under this card's controller's control that have the Zombie subtype,
/// creatures or not, "Zombie" read through this card's words (CR 612.2).
fn zombie_tokens_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    let state = q.state();
    state.obj(affected).token
        && q.controller(affected) == q.controller(source)
        && so_far.has_subtype(q.words(source).subtype(Subtype::Zombie))
}

/// "... have hexproof and menace" (CR 613.1f): one effect.
fn have_hexproof_and_menace(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    statics::have_hexproof(view, source, chars);
    statics::have_menace(view, source, chars);
}

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE_ARMY];

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        amass::amass_zombies::<1>,
        "When this creature enters, amass Zombies 1.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        zombie_tokens_you_control,
        have_hexproof_and_menace,
        "Zombie tokens you control have hexproof and menace.",
    )],
    ..oracle::GLEAMING_OVERSEER
};
