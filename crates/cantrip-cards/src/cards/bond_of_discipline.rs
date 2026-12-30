use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Tap all creatures your opponents control. Creatures you control gain lifelink until end of turn." (CR 701.26a, 611.2a): the
/// creatures tapped are those the opponents control as the spell resolves; the lifelink goes to the creatures you control then.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::tap_each_creature_opponents_control(g, item)?;
    g.end_sentence();
    effects::creatures_you_control_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::Lifelink]).0 }>(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::BOND_OF_DISCIPLINE };
