use cantrip_api::*;
use cantrip_mechanics::{destroy_target, effects, targets, tokens};
use cantrip_oracle as oracle;

/// The 2/2 black Pirate creature token with menace (CR 111.1, 111.4). No other card makes it yet.
pub static PIRATE_2_2_BLACK_MENACE: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Black)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(2),
    keywords: Keywords::of(&[Keyword::Menace]),
    text: "Menace",
    ..token!(Pirate)
};

fn create_a_pirate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &PIRATE_2_2_BLACK_MENACE, 1)?;
    Ok(())
}

/// "Destroy target artifact, creature, or enchantment. Create a Treasure token." (CR 701.8a, 608.2c): the Treasure comes even if the
/// permanent was not destroyed, as one with indestructible is not.
fn destroy_and_create_a_treasure(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    destroy_target(g, item, 0);
    tokens::create_a_treasure(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(2), create_a_pirate, "+2: Create a 2/2 black Pirate creature token with menace."),
        ability(
            loyalty(-3),
            destroy_and_create_a_treasure,
            "\u{2212}3: Destroy target artifact, creature, or enchantment. Create a Treasure token. (It's an artifact with \"{T}, Sacrifice this token: Add one mana of any color.\")",
        )
        .targets(&[target(targets::artifact_creature_or_enchantment_filter)]),
        ability(loyalty(-10), effects::target_player_life_total_becomes::<1>, "\u{2212}10: Target player's life total becomes 1.")
            .targets(&[targets::PLAYER]),
    ],
    ..oracle::VRASKA_RELIC_SEEKER
};

pub static EXTRA: &[&CardDef] = &[&PIRATE_2_2_BLACK_MENACE, &tokens::TREASURE];
