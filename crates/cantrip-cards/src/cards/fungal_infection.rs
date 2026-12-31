use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Target creature gets -1/-1 until end of turn. Create a 1/1 green Saproling creature token." (CR 611.2a, 701.7a): in that
/// order, the creature still there while the token is made, however little toughness it has left (the ruling; CR 704.3).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_creature_gets::<-1, -1>(g, item)?;
    g.end_sentence();
    tokens::create_a_saproling(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effect),
    ..oracle::FUNGAL_INFECTION
};

pub static EXTRA: &[&CardDef] = &[&tokens::SAPROLING];
