use cantrip_api::*;
use cantrip_mechanics::{delayed, tokens};
use cantrip_oracle as oracle;

pub static HORNET: CardDef = CardDef {
    name: "Hornet",
    has_cost: false,
    colors: Some(ColorSet::NONE),
    types: TypeSet::of(&[CardType::Artifact, CardType::Creature]),
    subtypes: SubtypeSet::of(&[Subtype::Insect]),
    power: Some(1),
    toughness: Some(1),
    keywords: Keywords::of(&[Keyword::Flying, Keyword::Haste]),
    ..CardDef::BLANK
};

/// "{3}, {T}: Create a 1/1 colorless Insect artifact creature token with flying and haste named Hornet. Destroy it at the beginning of the next end step." (CR 608.2).
fn create_hornet(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let hornets = tokens::create(g, item.controller, &HORNET, 1)?;
    g.end_sentence();
    delayed::at_next_end_step_about(g, item, 0, &hornets);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{3}").and(TAP), create_hornet,
        "{3}, {T}: Create a 1/1 colorless Insect artifact creature token with flying and haste named Hornet. Destroy it at the beginning of the next end step.")],
    delayed: &[delayed_trigger(delayed::destroy_carried, "Destroy it at the beginning of the next end step.")],
    ..oracle::HORNET_CANNON
};

pub static EXTRA: &[&CardDef] = &[&HORNET];
