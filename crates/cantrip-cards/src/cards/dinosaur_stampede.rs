use cantrip_api::*;
use cantrip_mechanics::{effects, lands};
use cantrip_oracle as oracle;

/// "Attacking creatures get +2/+0 until end of turn. Dinosaurs you control gain trample until end of turn." (CR 611.2c,
/// 612.2): two sentences, each fixing its creatures as it is carried out; any player's attackers, your Dinosaurs alone.
fn stampede(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::attacking_creatures_get(g, item.object, 2, 0);
    g.end_sentence();
    effects::of_subtype_you_control_gain_until_end_of_turn::<{ lands::sub(Subtype::Dinosaur) }, { Keywords::of(&[Keyword::Trample]).0 }>(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], stampede), ..oracle::DINOSAUR_STAMPEDE };
