use cantrip_api::*;
use cantrip_mechanics::{combat, tokens, triggers};
use cantrip_oracle as oracle;

/// "When this creature dies during combat, create four 1/1 green Dog creature tokens." Only a death in a combat phase counts
/// (CR 506.1, 700.4), so the trigger is tested against the state as the creature dies, then the ordinary dies test applies.
fn dies_during_combat(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    if !combat::during_combat(q) {
        return None;
    }
    triggers::this_dies(q, source, event)
}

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
        when(EventMask::ZONE_CHANGE, dies_during_combat),
        create_four_dogs,
        "When this creature dies during combat, create four 1/1 green Dog creature tokens.",
    )],
    ..oracle::MONGREL_PACK
};

pub static EXTRA: &[&CardDef] = &[&GREEN_DOG];
