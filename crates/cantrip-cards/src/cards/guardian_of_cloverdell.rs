use cantrip_api::*;
use cantrip_mechanics::{effects, lands, offering::of_subtype, tokens, triggers};
use cantrip_oracle as oracle;

/// The 1/1 white Kithkin Soldier creature token (CR 111.1, 111.4).
pub static KITHKIN_SOLDIER: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::White)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    ..token!(Kithkin Soldier)
};

/// "When this creature enters, create three 1/1 white Kithkin Soldier creature tokens." (CR 603.6a, 111.1): the three tokens are
/// created together as the ability resolves.
fn create_three_kithkin_soldiers(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &KITHKIN_SOLDIER, 3)?;
    Ok(())
}

/// "{G}, Sacrifice a Kithkin: You gain 1 life." (CR 119.3, 602.2): any Kithkin you control may be sacrificed, this creature and the
/// Kithkin Soldier tokens it made among them (CR 701.21a).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            create_three_kithkin_soldiers,
            "When this creature enters, create three 1/1 white Kithkin Soldier creature tokens.",
        ),
        ability(
            cost("{G}").and(sacrifice(1, of_subtype::<{ lands::sub(Subtype::Kithkin) }>)),
            effects::gain_life_amount::<1>,
            "{G}, Sacrifice a Kithkin: You gain 1 life.",
        ),
    ],
    ..oracle::GUARDIAN_OF_CLOVERDELL
};

pub static EXTRA: &[&CardDef] = &[&KITHKIN_SOLDIER];
