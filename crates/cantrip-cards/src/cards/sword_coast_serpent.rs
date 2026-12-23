use cantrip_api::*;
use cantrip_mechanics::{effects, history, statics::have_cant_be_blocked, targets};
use cantrip_oracle as oracle;

/// "As long as you've cast a noncreature spell this turn" (CR 601.2a, 611.3a): only the Serpent itself, and only for a
/// noncreature spell its controller cast this turn, resolved or not.
fn itself_while_you_cast_a_noncreature_spell(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    source == affected && history::cast_a_noncreature_spell_this_turn(q.history(), q.state().obj(source).controller)
}

/// The Adventure, Capsizing Wave: "Return target creature to its owner's hand." (CR 400.7)
pub static CAPSIZING_WAVE_CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::return_first_target_to_hand),
    ..oracle::CAPSIZING_WAVE
};

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        itself_while_you_cast_a_noncreature_spell,
        have_cant_be_blocked,
        "This creature can't be blocked as long as you've cast a noncreature spell this turn.",
    )],
    adventure: Some(&CAPSIZING_WAVE_CARD),
    ..oracle::SWORD_COAST_SERPENT
};

pub static EXTRA: &[&CardDef] = &[&CAPSIZING_WAVE_CARD];
