use cantrip_api::*;
use cantrip_mechanics::{effects, populate};
use cantrip_oracle as oracle;

/// "Populate. Creatures you control gain indestructible until end of turn." (CR 701.36a): the populate comes first, so the token it
/// makes is one of the creatures the second instruction gives indestructible (CR 611.2c). With no creature token, nothing is made
/// and the creatures still gain indestructible.
fn populate_then_creatures_gain_indestructible(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    populate::populate(g, item)?;
    effects::creatures_you_control_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::Indestructible]).0 }>(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], populate_then_creatures_gain_indestructible),
    ..oracle::ROOTBORN_DEFENSES
};
