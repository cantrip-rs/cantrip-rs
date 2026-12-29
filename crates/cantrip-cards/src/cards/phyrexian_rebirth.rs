use cantrip_api::*;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// The colorless Phyrexian Horror artifact creature token, whose size its maker gives (CR 111.4).
pub static PHYREXIAN_HORROR: CardDef = CardDef {
    types: TypeSet::of(&[CardType::Artifact, CardType::Creature]),
    power: Some(0),
    toughness: Some(0),
    ..token!(Phyrexian Horror)
};

/// "Destroy all creatures, then create an X/X colorless Phyrexian Horror artifact creature token, where X is the number of
/// creatures destroyed this way" (CR 701.8a, 111.4, 608.2c): what the destruction removed, so an indestructible creature or one
/// that regenerated is not counted, and a token is. With none destroyed the token is a 0/0 (CR 704.5f).
fn destroy_all_then_make_a_horror(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> = effects::creatures_on_the_battlefield(g);
    let x = g.destroy_all(&creatures).count() as i32;
    g.end_sentence();
    tokens::create_sized(g, item.object, item.controller, &PHYREXIAN_HORROR, (x, x), 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], destroy_all_then_make_a_horror), ..oracle::PHYREXIAN_REBIRTH };

pub static EXTRA: &[&CardDef] = &[&PHYREXIAN_HORROR];
