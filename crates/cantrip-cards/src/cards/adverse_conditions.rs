use cantrip_api::*;
use cantrip_mechanics::{devoid, effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Tap up to two target creatures. Those creatures don't untap during their controller's next untap step. Create a 1/1 colorless
/// Eldrazi Scion creature token. It has "Sacrifice this token: Add {C}."" (CR 701.26a, 502.3, 111.1): the creatures that are still
/// legal targets are tapped and kept tapped through their controller's next untap step, then the caster makes the Scion.
fn tap_up_to_two_and_make_a_scion(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::tap_and_keep_tapped(g, item)?;
    tokens::create_eldrazi_scions::<1>(g, item)
}

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    spell: spell(&[targets::CREATURE.between(0, 2)], tap_up_to_two_and_make_a_scion),
    ..oracle::ADVERSE_CONDITIONS
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELDRAZI_SCION];
