use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// Four 1/1 green Dogs for the controller of the dead creature (CR 111.1, 603.6c).
fn create_four_dogs(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &GREEN_DOG, 4)?;
    Ok(())
}

/// The 1/1 green Dog creature token Mongrel Pack makes. The white Dog in `tokens` is another card's token, so this one is private.
static GREEN_DOG: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Green)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    ..token!(Dog)
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::ZONE_CHANGE, triggers::this_dies_during_combat),
        create_four_dogs,
        "When this creature dies during combat, create four 1/1 green Dog creature tokens.",
    )],
    ..oracle::MONGREL_PACK
};

pub static EXTRA: &[&CardDef] = &[&GREEN_DOG];
