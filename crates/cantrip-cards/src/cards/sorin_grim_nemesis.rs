use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Sorin deals X damage to target creature or planeswalker and you gain X life." (CR 120.3, 119.3, 107.3a)
fn drain_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_target_and_gain_life(g, item, item.x, i32::try_from(item.x).unwrap_or(i32::MAX))
}

/// "Create a number of 1/1 black Vampire Knight creature tokens with lifelink equal to the highest life total among all players."
/// (CR 608.2h): the life totals as it resolves.
fn a_host_of_knights(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let highest = g.state().apnap().map(|p| g.state().player(p).life).max().unwrap_or(0).max(0);
    tokens::create(g, item.controller, &VAMPIRE_KNIGHT, highest as u32)?;
    Ok(())
}

pub static VAMPIRE_KNIGHT: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Black)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    keywords: Keywords::of(&[Keyword::Lifelink]),
    text: "Lifelink",
    ..token!(Vampire Knight)
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            loyalty(1),
            effects::reveal_top_to_hand_and_each_opponent_loses_its_mana_value,
            "+1: Reveal the top card of your library and put that card into your hand. Each opponent loses life equal to its mana value.",
        ),
        ability(loyalty_minus_x(), drain_x, "\u{2212}X: Sorin deals X damage to target creature or planeswalker and you gain X life.")
            .targets(&[targets::CREATURE_OR_PLANESWALKER]),
        ability(
            loyalty(-9),
            a_host_of_knights,
            "\u{2212}9: Create a number of 1/1 black Vampire Knight creature tokens with lifelink equal to the highest life total among all players.",
        ),
    ],
    ..oracle::SORIN_GRIM_NEMESIS
};

pub static EXTRA: &[&CardDef] = &[&VAMPIRE_KNIGHT];
