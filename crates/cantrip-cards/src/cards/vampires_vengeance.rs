use cantrip_api::*;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// "Vampires' Vengeance deals 2 damage to each non-Vampire creature. Create a Blood token." The damage is dealt first, then the
/// token is created (CR 120.3, 608.2c, 111.10g). "Vampire" is a word of the spell's text, read through its words (CR 612).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let vampire = g.words(item.object).subtype(Subtype::Vampire);
    effects::damage_each_creature_not_of_subtype(g, item, vampire, 2);
    g.end_sentence();
    tokens::create_blood(g, item.controller)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::VAMPIRES_VENGEANCE };

pub static EXTRA: &[&CardDef] = &[&tokens::BLOOD];
