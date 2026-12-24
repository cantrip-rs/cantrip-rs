use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

/// The 2/2 colorless Pincher creature token (CR 111.4), made by Summoning Station.
pub static PINCHER: CardDef = CardDef {
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(2),
    ..token!(Pincher)
};

/// "{T}: Create a 2/2 colorless Pincher creature token." (CR 602.2, 111.1).
fn create_pincher(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &PINCHER, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, create_pincher, "{T}: Create a 2/2 colorless Pincher creature token."),
        triggered(
            when(EventMask::ZONE_CHANGE, triggers::of_types_dies::<{ triggers::types::ARTIFACT }>),
            effects::may_untap_self,
            "Whenever an artifact is put into a graveyard from the battlefield, you may untap this artifact.",
        ),
    ],
    ..oracle::SUMMONING_STATION
};

pub static EXTRA: &[&CardDef] = &[&PINCHER];
