use cantrip_api::*;
use cantrip_mechanics::{devoid, effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Counter target spell unless its controller pays {1}. You create a 1/1 colorless Eldrazi Scion creature token. It has
/// "Sacrifice this token: Add {C}."" (CR 701.6a, 118.12, 111.1): the spell is countered unless its controller pays {1}, then the
/// caster makes the Scion whether or not the spell was countered.
fn counter_unless_pays_one_and_make_a_scion(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::counter_first_target_unless_pays::<1>(g, item)?;
    tokens::create_eldrazi_scions::<1>(g, item)
}

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    spell: spell(&[targets::SPELL], counter_unless_pays_one_and_make_a_scion),
    ..oracle::ABSTRUSE_INTERFERENCE
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELDRAZI_SCION];
