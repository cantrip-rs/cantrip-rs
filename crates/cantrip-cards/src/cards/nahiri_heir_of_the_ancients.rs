use cantrip_api::*;
use cantrip_mechanics::{attach, damage_target, library, targets};
use cantrip_oracle as oracle;

/// The 1/1 white Kor Warrior creature token.
static KOR_WARRIOR: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::White)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    ..token!(Kor Warrior)
};

/// −2: "Look at the top six cards of your library. You may reveal a Warrior or Equipment card from among them and put it into your
/// hand. Put the rest on the bottom of your library in a random order." (CR 401.4, 701.20a): the two types are read through the
/// words of Nahiri's own text (CR 612).
fn look_for_a_warrior_or_equipment(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let words = g.words(item.object);
    let (warrior, equipment) = (words.subtype(Subtype::Warrior), words.subtype(Subtype::Equipment));
    let wanted = |c: &Chars| c.has_subtype(warrior) || c.has_subtype(equipment);
    library::look_at_top(g, item.controller, item.object, 6, (0, 1), true, wanted, library::Rest::BottomRandom)?;
    Ok(())
}

/// −3: "Nahiri deals damage to target creature or planeswalker equal to twice the number of Equipment you control." (CR 608.2h.)
fn damage_twice_your_equipment(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let equipment = attach::equipment_controlled(g, item.controller).len() as u32;
    damage_target(g, item, 0, 2 * equipment);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            loyalty(1),
            |g, item| attach::create_a_token_and_may_equip_it(g, item, &KOR_WARRIOR),
            "+1: Create a 1/1 white Kor Warrior creature token. You may attach an Equipment you control to it.",
        ),
        ability(
            loyalty(-2),
            look_for_a_warrior_or_equipment,
            "\u{2212}2: Look at the top six cards of your library. You may reveal a Warrior or Equipment card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.",
        ),
        ability(
            loyalty(-3),
            damage_twice_your_equipment,
            "\u{2212}3: Nahiri deals damage to target creature or planeswalker equal to twice the number of Equipment you control.",
        )
        .targets(&[targets::CREATURE_OR_PLANESWALKER]),
    ],
    ..oracle::NAHIRI_HEIR_OF_THE_ANCIENTS
};

pub static EXTRA: &[&CardDef] = &[&KOR_WARRIOR];
