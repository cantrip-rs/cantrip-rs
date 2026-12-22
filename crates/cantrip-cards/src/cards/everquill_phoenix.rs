use cantrip_api::*;
use cantrip_mechanics::{effects, mutate, targets, tokens};
use cantrip_oracle as oracle;

fn phoenix_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::subtype_card_in_your_graveyard(q, asker, t, &[Subtype::Phoenix])
}

/// The red artifact token named Feather (CR 111.4) with the ability that sacrifices it to return a Phoenix card.
pub static FEATHER: CardDef = CardDef {
    name: "Feather",
    has_cost: false,
    colors: Some(ColorSet::of(Color::Red)),
    types: TypeSet::of(&[CardType::Artifact]),
    abilities: &[ability(
        cost("{1}").and(SACRIFICE_THIS),
        effects::return_first_target_to_battlefield_tapped,
        "{1}, Sacrifice this token: Return target Phoenix card from your graveyard to the battlefield tapped.",
    )
    .targets(&[target(phoenix_card_in_your_graveyard)])],
    text: "{1}, Sacrifice this token: Return target Phoenix card from your graveyard to the battlefield tapped.",
    ..CardDef::BLANK
};

fn create_a_feather(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &FEATHER, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    ways: &[mutate::way(mana("{3}{R}"), "Mutate {3}{R}")],
    abilities: &[triggered(
        mutate::THIS_MUTATES,
        create_a_feather,
        "Whenever this creature mutates, create a red artifact token named Feather with \"{1}, Sacrifice this token: Return target Phoenix card from your graveyard to the battlefield tapped.\"",
    )],
    ..oracle::EVERQUILL_PHOENIX
};

pub static EXTRA: &[&CardDef] = &[&FEATHER];
