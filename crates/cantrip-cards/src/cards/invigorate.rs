use cantrip_api::*;
use cantrip_mechanics::{effects, lands::sub, opponent_gains_life, statics, targets};
use cantrip_oracle as oracle;

static AN_OPPONENT_GAINS_LIFE: pay::PayRule = opponent_gains_life::an_opponent_gains_life::<3>();

/// "If you control a Forest, rather than pay this spell's mana cost, you may have an opponent gain 3 life." (CR 118.9, 118.3, 119.7):
/// the Forest is a land type, read through the spell's words (CR 612), as the casting begins. "Target creature gets +4/+4 until end
/// of turn."
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::target_creature_gets::<4, 4>),
    ways: &[way(part(&AN_OPPONENT_GAINS_LIFE, 1), ZoneKind::Hand, "Have an opponent gain 3 life")
        .condition(statics::you_control_a::<{ sub(Subtype::Forest) }>)],
    ..oracle::INVIGORATE
};
