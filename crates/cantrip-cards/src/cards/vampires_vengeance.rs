use cantrip_api::*;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// "Vampires' Vengeance deals 2 damage to each non-Vampire creature. Create a Blood token." (CR 120.3, 111.10g): the creature
/// type is read through the words of this card's text (CR 612.2).
fn vengeance(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let vampire = g.words(item.object).subtype(Subtype::Vampire);
    effects::damage_each_creature_where(g, item, 2, |g, id| !g.chars(id).has_subtype(vampire));
    g.end_sentence();
    tokens::create_blood(g, item.controller)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], vengeance), ..oracle::VAMPIRES_VENGEANCE };

pub static EXTRA: &[&CardDef] = &[&tokens::BLOOD];
