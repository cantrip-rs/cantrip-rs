use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{effects, lands, untapped_subtype_you_control};
use cantrip_oracle as oracle;

pub static KITHKIN_SOLDIER: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::White)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    ..token!(Kithkin Soldier)
};

/// "When this creature enters, create three 1/1 white Kithkin Soldier creature tokens."
fn three_kithkin(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &KITHKIN_SOLDIER, 3)?;
    Ok(())
}

/// "This creature gets +2/+0 and gains flying until end of turn." (CR 613.4c, 613.1f)
fn plus_two_and_flying(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::this_gets_and_gains(g, item, 2, 0, Keyword::Flying)
}

pub static EXTRA: &[&CardDef] = &[&KITHKIN_SOLDIER];

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, three_kithkin, "When this creature enters, create three 1/1 white Kithkin Soldier creature tokens."),
        ability(
            tap_untapped(3, untapped_subtype_you_control::<{ lands::sub(Subtype::Kithkin) }>),
            plus_two_and_flying,
            "Tap three untapped Kithkin you control: This creature gets +2/+0 and gains flying until end of turn.",
        ),
    ],
    ..oracle::CLOUDGOAT_RANGER
};
