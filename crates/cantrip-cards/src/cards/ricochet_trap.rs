use cantrip_api::*;
use cantrip_mechanics::{effects, history, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Change the target of target spell with a single target" (CR 115.7a), as Misdirection does.
    spell: spell(&[targets::SPELL_WITH_A_SINGLE_TARGET], effects::change_first_target),
    // "You may pay {R} rather than pay this spell's mana cost" (CR 118.9).
    ways: &[way(cost("{R}"), ZoneKind::Hand, "Pay {R}").condition(history::an_opponent_cast_a_blue_spell_this_turn)],
    ..oracle::RICOCHET_TRAP
};
