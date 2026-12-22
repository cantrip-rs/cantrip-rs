use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "If an opponent cast a blue spell this turn, you may pay {R} rather than pay this spell's mana cost" (CR 118.9): a
/// spell an opponent of the caster cast this turn that was blue as it became cast, wherever it is now.
fn an_opponent_cast_a_blue_spell_this_turn(q: &dyn Query, asker: &Asker) -> bool {
    q.state().opponents_ever(asker.controller).any(|opponent| {
        q.history().casts_by(opponent).any(|cast| cast.chars(q).colors.has(q.words(asker.source).color(Color::Blue)))
    })
}

pub static CARD: CardDef = CardDef {
    // "Change the target of target spell with a single target" (CR 115.7a), as Misdirection does.
    spell: spell(&[targets::SPELL_WITH_A_SINGLE_TARGET], effects::change_first_target),
    ways: &[way(cost("{R}"), ZoneKind::Hand, "Pay {R}").condition(an_opponent_cast_a_blue_spell_this_turn)],
    ..oracle::RICOCHET_TRAP
};
